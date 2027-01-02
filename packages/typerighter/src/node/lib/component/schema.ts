// Prop-to-JSON-Schema conversion and resource declaration extraction
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import type {
  ComponentMetaChecker,
  PropertyMeta,
  PropertyMetaSchema,
} from 'vue-component-meta';
// Loaded at vite config time, before @ alias is available
// eslint-disable-next-line no-restricted-imports
import {
  makeOptional,
} from '../../../shared/types/json-schema';
// eslint-disable-next-line no-restricted-imports
import type {
  JsonSchema,
} from '../../../shared/types/json-schema';

export interface ComponentPropertyEntry {
  schema: JsonSchema;
  description?: string;
}

export interface ContractEntry {
  source: string;
  props?: Record<string, ComponentPropertyEntry>;
  slots?: string[];
  deprecated?: string;
  resource?: {
    fields: Record<
      string,
      {
        from: string;
        name: string;
      }
    >;
  };
}

// Build a component contract from a list of components using a pre-created checker
export function buildContractWithChecker (
  components: Array<{
    name: string;
    absolutePath: string;
  }>,
  projectRoot: string,
  checker: ComponentMetaChecker,
): Record<string, ContractEntry> {
  const contract: Record<string, ContractEntry> = {};

  for (const component of components) {
    const source = `./${path.relative(projectRoot, component.absolutePath)}`;

    try {
      const meta = checker.getComponentMeta(component.absolutePath);
      const props: Record<string, ComponentPropertyEntry> = {};
      let hasAnyProperty = false;

      for (const property of meta.props) {
        // Skip global HTML attributes injected by vue-component-meta
        if (property.global) continue;

        const schema = convertPropertyMetaToSchema(property.schema);

        if (schema !== undefined) {
          const entry: ComponentPropertyEntry = {
            schema: property.required ? schema : makeOptional(schema),
          };

          if (property.description) {
            entry.description = property.description;
          }
          props[property.name] = entry;
          hasAnyProperty = true;
        }
      }

      const allSlotNames = new Set([
        'default',
        ...meta.slots.map((slot) => slot.name),
      ]);
      const slotNames = meta.slots
        .map((slot) => slot.name)
        .filter((name) => name !== 'default');

      const resource = extractResourceDeclaration(
        component.absolutePath,
        allSlotNames,
      );

      contract[component.name] = {
        source,
        props: hasAnyProperty ? props : undefined,
        slots: 0 < slotNames.length ? slotNames : undefined,
        resource,
      };
    } catch {
      // Component failed to parse: register without props so the name is still known
      contract[component.name] = {
        source,
      };
    }
  }

  return contract;
}

// Homogeneous array -> { type: "array", items: <element> }
function convertArrayElementsToSchema (
  elements: PropertyMetaSchema[] | undefined,
): JsonSchema | undefined {
  if (!elements || elements.length !== 1) return undefined;

  const inner = convertPropertyMetaToSchema(elements[0]);

  return inner === undefined
    ? undefined
    : {
      type: 'array',
      items: inner,
    };
}

// Named fields -> product schema, index signature -> dict schema
function convertObjectToSchema (
  type: string,
  propertySchema: Record<string, PropertyMeta> | undefined,
): JsonSchema | undefined {
  // Has named properties -> product type
  if (propertySchema && 0 < Object.keys(propertySchema).length) {
    return convertPropertiesToProductSchema(propertySchema);
  }

  // Regex fallback for index signatures (vue-component-meta lacks structured info)
  const match =
    /^(?:Record<string,\s*(\w+)>|\{\s*\[key:\s*string\]:\s*(\w+);\s*\})$/.exec(
      type,
    );

  if (!match) return undefined;

  const valueSchema = convertPrimitiveTypeToSchema((match[1] ?? match[2])!);

  return valueSchema === undefined
    ? undefined
    : {
      type: 'object',
      additionalProperties: valueSchema,
    };
}

// Map TS primitive name to JSON Schema leaf
function convertPrimitiveTypeToSchema (type: string): JsonSchema | undefined {
  switch (type) {
    case 'string':
      return {
        type: 'string',
      };
    case 'number':
      return {
        type: 'number',
      };
    case 'boolean':
      return {
        type: 'boolean',
      };
    default: {
      // Handle raw union strings like 'number | "auto"' from strict:false mode
      if (type.includes(' | ')) {
        const members = type.split(' | ').map((part) => part.trim());
        const isNullable = members.some(
          (part) => part === 'undefined' || part === 'null',
        );
        const concrete = members.filter(
          (part) => part !== 'undefined' && part !== 'null',
        );

        if (concrete.length === 0) return undefined;
        const schemas: JsonSchema[] = [];

        for (const member of concrete) {
          // Quoted string literal like '"auto"'
          if (member.startsWith('"') || member.startsWith('\'')) {
            const unquoted = member.replace(/^["']|["']$/g, '');

            schemas.push({
              const: unquoted,
            });
          } else {
            const inner = convertPrimitiveTypeToSchema(member);

            if (inner === undefined) return undefined;
            schemas.push(inner);
          }
        }
        const schema =
          schemas.length === 1
            ? schemas[0]
            : ({
              oneOf: schemas,
            } as JsonSchema);

        return isNullable ? makeOptional(schema) : schema;
      }

      // Handle array shorthand like 'string[]'
      if (type.endsWith('[]')) {
        const inner = convertPrimitiveTypeToSchema(type.slice(0, -2).trim());

        return inner === undefined
          ? undefined
          : {
            type: 'array',
            items: inner,
          };
      }

      return undefined;
    }
  }
}

// Recursively map each field, collect required list
function convertPropertiesToProductSchema (
  propertySchema: Record<string, PropertyMeta>,
): JsonSchema | undefined {
  const properties: Record<string, JsonSchema> = {};
  const requiredFields: string[] = [];

  for (const [
    key,
    property,
  ] of Object.entries(propertySchema)) {
    const valueSchema = convertPropertyMetaToSchema(property.schema);

    if (valueSchema === undefined) return undefined;

    properties[key] = valueSchema;
    if (property.required) requiredFields.push(key);
  }

  const schema: JsonSchema = {
    type: 'object',
    properties,
    additionalProperties: false,
  };

  if (0 < requiredFields.length) {
    schema.required = requiredFields;
  }

  return schema;
}

// Dispatch on PropertyMetaSchema kind: string -> primitive, enum/array/object -> recurse
function convertPropertyMetaToSchema (
  schema: PropertyMetaSchema,
): JsonSchema | undefined {
  if (typeof schema === 'string') return convertPrimitiveTypeToSchema(schema);

  switch (schema.kind) {
    case 'enum':
      return convertUnionMembersToSchema(schema.schema);
    case 'array':
      return convertArrayElementsToSchema(schema.schema);
    case 'object':
      return convertObjectToSchema(schema.type, schema.schema);
    case 'literal':
      if ('value' in schema) {
        return {
          const: schema.value as string | number | boolean,
        };
      }

      return undefined;
    default:
      return undefined;
  }
}

// Strip undefined/null from union, handle single-type and literal enum unions
function convertUnionMembersToSchema (
  members: PropertyMetaSchema[] | undefined,
): JsonSchema | undefined {
  const all = members ?? [];
  const isNullable = all.some(
    (member) => member === 'undefined' || member === 'null',
  );
  const concrete = all.filter(
    (member) => member !== 'undefined' && member !== 'null',
  );

  if (concrete.length === 0) return undefined;

  // Single-member union after stripping nullability
  if (concrete.length === 1) {
    const inner = convertPropertyMetaToSchema(concrete[0]);

    if (inner === undefined) return undefined;

    return isNullable ? makeOptional(inner) : inner;
  }

  // All members are literal values: emit { enum: [...] }
  const literals = concrete.every(
    (member) => typeof member === 'object' && member.kind === 'literal',
  );

  if (literals) {
    const values: (string | number | boolean)[] = [];

    for (const member of concrete) {
      // kind === 'literal' always has value, but guard defensively
      if (typeof member === 'string' || !('value' in member)) return undefined;
      values.push(member.value as string | number | boolean);
    }
    const schema: JsonSchema = {
      enum: values,
    };

    return isNullable ? makeOptional(schema) : schema;
  }

  // Mixed union (e.g. number | 'auto'): convert each member individually
  const schemas: JsonSchema[] = [];

  for (const member of concrete) {
    const inner = convertPropertyMetaToSchema(member);

    if (inner === undefined) return undefined;
    schemas.push(inner);
  }

  if (schemas.length === 0) return undefined;

  const schema: JsonSchema = {
    oneOf: schemas,
  };

  return isNullable ? makeOptional(schema) : schema;
}

// Extract defineResource({ fields: { ... } }) macro from a Vue SFC source file
// Returns the fields object or undefined if the component doesn't declare a resource
function extractResourceDeclaration (
  filePath: string,
  knownSlots: Set<string>,
): ContractEntry['resource'] {
  let source: string;

  try {
    source = fs.readFileSync(filePath, 'utf-8');
  } catch {
    return undefined;
  }

  // Find defineResource( and extract the balanced {...} argument (handles nested braces)
  const marker = /defineResource\s*\(\s*\{/.exec(source);

  if (!marker) return undefined;

  const objectStart = marker.index + marker[0].length - 1;
  let depth = 1;
  let position = objectStart + 1;

  while (position < source.length && 0 < depth) {
    if (source[position] === '{') depth++;
    else if (source[position] === '}') depth--;
    position++;
  }

  if (depth !== 0) return undefined;

  const objectSource = source.slice(objectStart, position);

  try {
    // Evaluate in an empty sandbox: no access to globals, require, process, etc
    // Only static object literals with primitives are allowed
    const parsed = vm.runInNewContext(
      `(${objectSource})`,
      Object.create(null),
      {
        timeout: 100,
      },
    );

    if (
      parsed
      && typeof parsed === 'object'
      && parsed.fields
      && typeof parsed.fields === 'object'
    ) {
      const fields: Record<
        string,
        {
          from: string;
          name: string;
        }
      > = {};

      for (const [
        key,
        value,
      ] of Object.entries(parsed.fields)) {
        if (
          value
          && typeof value === 'object'
          && 'from' in value
          && 'name' in value
          && typeof (value as Record<string, unknown>).from === 'string'
          && typeof (value as Record<string, unknown>).name === 'string'
        ) {
          const from = (value as Record<string, string>).from;
          const name = (value as Record<string, string>).name;

          // Validate slot names exist on the component
          if (from === 'slot' && !knownSlots.has(name)) continue;

          fields[key] = {
            from,
            name,
          };
        }
      }

      return 0 < Object.keys(fields).length
        ? {
          fields,
        }
        : undefined;
    }
  } catch {
    // Malformed defineResource argument - skip silently
  }

  return undefined;
}
