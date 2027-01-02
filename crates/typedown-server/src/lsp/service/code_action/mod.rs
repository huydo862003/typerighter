use lsp_types::{
  CodeAction, CodeActionKind, CodeActionParams, CodeActionResponse, Command, TextEdit,
  WorkspaceEdit,
};
use ropey::Rope;
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::evaluate::evaluate_typ::evaluate_typ;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::members::members;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::db::derived::typechecker::expected_node_typ::expected_node_typ;
use typedown_lang::db::types::{File, Project, ProjectRedNode, SymbolKind, TdStaticTyp, TdTypEnum};
use typedown_lang::db::types::{Scope, ScopeKind};
use typedown_lang::db::utils::get_mapping_schema_name;
use typedown_lang::syntax::ast::YamlMappingEntry;
use typedown_lang::syntax::ast::{AstNode, Expr, SourceFile};
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;
use typedown_types::istr::IStr;

use crate::core::analysis::Analysis;
use crate::core::utils::ast::{find_ancestor, is_in_mapping_value_position, node_at_offset};
use crate::core::utils::position::lsp_position_to_byte_offset;
use crate::core::utils::uri::uri_to_path;
use crate::lsp::service::commands;
use crate::lsp::service::commands::create_linked_resource::{
  CreateLinkedResourceArgs, InsertContext,
};
use crate::lsp::service::template::{collect_schema_names, collect_schemas, slugify};
use crate::lsp::service::utils::schema::{convert_file_name_to_label, find_forward_link_fields};

pub fn resolve_code_action(
  analysis: &Analysis,
  params: CodeActionParams,
) -> Option<CodeActionResponse> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let path = uri_to_path(&params.text_document.uri)?;
  let file = *project.value(db).files.clone().get(&path)?;
  let root = parse_file(db, project, file).value(db).ast.node.clone();
  let source = SourceFile::cast(root.clone())?;

  let mut actions: Vec<lsp_types::CodeActionOrCommand> = Vec::new();
  let requested_kinds = &params.context.only;

  let rope = analysis.file_rope(&path)?;

  // Schema initialization for empty frontmatter
  if source
    .frontmatter()
    .is_none_or(|frontmatter| frontmatter.mapping().is_none())
  {
    // Check actual file content for --- delimiters
    // (the parser creates a YamlFrontmatter node even for files without them)
    let first_line = rope.line(0).to_string();
    let has_delimiters = first_line.starts_with("---");

    // When delimiters exist, insert content between them; find the closing --- line
    let insert_range = if has_delimiters {
      let closing_line = (1..rope.len_lines())
        .find(|&line| rope.line(line).to_string().starts_with("---"))
        .unwrap_or(1) as u32;
      lsp_types::Range {
        start: lsp_types::Position {
          line: 1,
          character: 0,
        },
        end: lsp_types::Position {
          line: closing_line,
          character: 0,
        },
      }
    } else {
      // No delimiters: insert from start of file
      lsp_types::Range {
        start: lsp_types::Position {
          line: 0,
          character: 0,
        },
        end: lsp_types::Position {
          line: 0,
          character: 0,
        },
      }
    };

    let file_label = path
      .file_name()
      .and_then(|name| name.to_str())
      .map(convert_file_name_to_label);
    for (name, template) in collect_schemas(db, project, file_label.as_deref()) {
      let new_text = if has_delimiters {
        format!(
          "_type: {name}
{template}"
        )
      } else {
        format!(
          "---
_type: {name}
{template}---
"
        )
      };
      let edit = TextEdit {
        range: insert_range,
        new_text,
      };

      actions.push(lsp_types::CodeActionOrCommand::CodeAction(CodeAction {
        title: format!("Initialize as {name}"),
        kind: Some(CodeActionKind::QUICKFIX),
        edit: Some(WorkspaceEdit {
          #[allow(clippy::disallowed_types)]
          changes: Some(std::collections::HashMap::from_iter([(
            params.text_document.uri.clone(),
            vec![edit],
          )])),
          ..Default::default()
        }),
        ..Default::default()
      }));
    }
  }
  let offset = lsp_position_to_byte_offset(&rope, params.range.start)?;
  if let Some(node) = node_at_offset(root, offset.saturating_sub(1)) {
    // 1. Schema-typed frontmatter field
    let has_field_forward_link =
      if let Some(action) = create_linked_for_typed_field(db, project, file, &node, &params) {
        actions.push(lsp_types::CodeActionOrCommand::CodeAction(action));
        true
      } else {
        false
      };

    // 2. Markdown body
    if let Some(action) = create_linked_for_markdown_body(db, project, &node, &params, &rope) {
      actions.push(lsp_types::CodeActionOrCommand::CodeAction(action));
    }

    // 3. Frontmatter-wide forward link (when cursor is not directly on a typed field)
    if !has_field_forward_link
      && let Some(action) = create_forward_link_from_schema(db, project, file, &node, &params)
    {
      actions.push(lsp_types::CodeActionOrCommand::CodeAction(action));
    }

    // 4. Backward link (from frontmatter or markdown body)
    if let Some(action) = create_backward_link(db, project, file, &node, &params) {
      actions.push(lsp_types::CodeActionOrCommand::CodeAction(action));
    }
  }

  // Filter by requested kinds
  if let Some(only_kind) = requested_kinds {
    actions.retain(|action| {
      let kind = match action {
        lsp_types::CodeActionOrCommand::CodeAction(action) => action.kind.as_ref(),
        _ => None,
      };
      kind.is_some_and(|kind| {
        only_kind
          .iter()
          .any(|only_kind| kind.as_str().starts_with(only_kind.as_str()))
      })
    });
  }

  if actions.is_empty() {
    return None;
  }
  Some(actions)
}

// Trigger from anywhere in frontmatter or body when the file's schema has non-computed resource fields
fn create_forward_link_from_schema(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
  params: &CodeActionParams,
) -> Option<CodeAction> {
  let in_frontmatter = find_ancestor(node, SyntaxKind::YamlFrontmatter).is_some();
  let in_body = find_ancestor(node, SyntaxKind::MdBody).is_some();
  if !in_frontmatter && !in_body {
    return None;
  }

  let candidates = find_forward_link_fields(db, project, file);
  if candidates.is_empty() {
    return None;
  }

  let mut prompts = Vec::new();
  let (schema, insert_context, title) = if candidates.len() == 1 {
    let (field_name, target_schema, is_list) = &candidates[0];
    let context = if *is_list {
      InsertContext::FrontmatterListItem
    } else {
      InsertContext::FrontmatterValue
    };
    (
      target_schema.clone(),
      context,
      format!("Create new {target_schema} and link to {field_name}"),
    )
  } else {
    let choices: Vec<String> = candidates
      .iter()
      .map(|(field_name, target_schema, _)| format!("{field_name} ({target_schema})"))
      .collect();
    prompts.push(commands::Prompt::Select {
      field: "field".to_string(),
      prompt: "Field to link from:".to_string(),
      choices,
    });
    (
      String::new(),
      InsertContext::FrontmatterValue,
      "Create new file linking forward".to_string(),
    )
  };

  prompts.push(commands::Prompt::Input {
    field: "filename".to_string(),
    prompt: "Filename:".to_string(),
    default: Some("untitled".to_string()),
  });

  let args = CreateLinkedResourceArgs {
    schema,
    source_uri: params.text_document.uri.as_str().to_string(),
    line: params.range.start.line,
    character: params.range.start.character,
    insert_context,
    filename: String::new(),
    prompts,
  };

  Some(CodeAction {
    title,
    kind: Some(CodeActionKind::REFACTOR),
    command: Some(Command {
      title: "Create forward link".to_string(),
      command: commands::CREATE_LINKED_RESOURCE.to_string(),
      arguments: Some(vec![serde_json::to_value(args).ok()?]),
    }),
    ..Default::default()
  })
}

// Trigger on schema-typed frontmatter fields (e.g., assignee: on a Task with type Person)
fn create_linked_for_typed_field(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
  params: &CodeActionParams,
) -> Option<CodeAction> {
  let entry = find_ancestor(node, SyntaxKind::YamlMappingEntry)?;
  let key_text = YamlMappingEntry::cast(entry.clone())?
    .key()?
    .as_str()
    .to_string();

  // Computed fields cannot be assigned on instances
  if is_computed_field_on_file(db, project, file, &key_text) {
    return None;
  }

  let typ = resolve_entry_type(db, project, file, node, &entry)?;
  let schema_name = extract_schema_name(db, &typ)?;

  let insert_context = if is_list_typed(db, &typ) {
    InsertContext::FrontmatterListItem
  } else {
    InsertContext::FrontmatterValue
  };

  let args = CreateLinkedResourceArgs {
    schema: schema_name.clone(),
    source_uri: params.text_document.uri.as_str().to_string(),
    line: params.range.start.line,
    character: params.range.start.character,
    insert_context,
    filename: String::new(),
    prompts: vec![commands::Prompt::Input {
      field: "filename".to_string(),
      prompt: format!("New {schema_name} filename:"),
      default: Some("untitled".to_string()),
    }],
  };

  Some(CodeAction {
    title: format!("Create new {schema_name} and link to {key_text}"),
    kind: Some(CodeActionKind::REFACTOR),
    command: Some(Command {
      title: format!("Create new {schema_name}"),
      command: commands::CREATE_LINKED_RESOURCE.to_string(),
      arguments: Some(vec![serde_json::to_value(args).ok()?]),
    }),
    ..Default::default()
  })
}

// Trigger when cursor is in markdown body
fn create_linked_for_markdown_body(
  db: &TypedownDatabase,
  project: Project,
  node: &RedNode,
  params: &CodeActionParams,
  rope: &Rope,
) -> Option<CodeAction> {
  // Must be in markdown body, not frontmatter, not inside ${} interpolation
  find_ancestor(node, SyntaxKind::MdBody)?;
  if find_ancestor(node, SyntaxKind::YamlFrontmatter).is_some() {
    return None;
  }
  if find_ancestor(node, SyntaxKind::InterpFragment).is_some() {
    return None;
  }

  let schema_names = collect_schema_names(db, project);
  if schema_names.is_empty() {
    return None;
  }

  // Use selected text as filename slug default
  let has_selection = params.range.start != params.range.end;
  let selected_text = if has_selection {
    extract_text_from_rope(rope, &params.range)
  } else {
    String::new()
  };
  let default_filename = if selected_text.is_empty() {
    "untitled".to_string()
  } else {
    slugify(&selected_text)
  };

  let args = CreateLinkedResourceArgs {
    schema: String::new(),
    source_uri: params.text_document.uri.as_str().to_string(),
    line: params.range.start.line,
    character: params.range.start.character,
    insert_context: InsertContext::MarkdownBody,
    filename: String::new(),
    prompts: vec![
      commands::Prompt::Select {
        field: "schema".to_string(),
        prompt: "Schema:".to_string(),
        choices: schema_names,
      },
      commands::Prompt::Input {
        field: "filename".to_string(),
        prompt: "Filename:".to_string(),
        default: Some(default_filename),
      },
    ],
  };

  Some(CodeAction {
    title: "Create new file and link here".to_string(),
    kind: Some(CodeActionKind::REFACTOR),
    command: Some(Command {
      title: "Create linked resource".to_string(),
      command: commands::CREATE_LINKED_RESOURCE.to_string(),
      arguments: Some(vec![serde_json::to_value(args).ok()?]),
    }),
    ..Default::default()
  })
}

// Trigger when current file has a schema and other schemas reference it
fn create_backward_link(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
  params: &CodeActionParams,
) -> Option<CodeAction> {
  let source_schema_name = get_file_schema_name(db, project, file)?;
  let candidates = find_schemas_with_field_typed_as(db, project, &source_schema_name);
  if candidates.is_empty() {
    return None;
  }

  // Also trigger from markdown body (#5)
  let in_frontmatter = find_ancestor(node, SyntaxKind::YamlFrontmatter).is_some();
  let in_body = find_ancestor(node, SyntaxKind::MdBody).is_some();
  if !in_frontmatter && !in_body {
    return None;
  }

  let mut prompts = vec![];

  let mut unique_schemas: Vec<String> = candidates
    .iter()
    .map(|(schema, _)| schema.clone())
    .collect();
  unique_schemas.dedup();

  let (schema, field) = if candidates.len() == 1 {
    candidates[0].clone()
  } else if unique_schemas.len() == 1 {
    let field_choices: Vec<String> = candidates.iter().map(|(_, field)| field.clone()).collect();
    prompts.push(commands::Prompt::Select {
      field: "field".to_string(),
      prompt: "Field to link back with:".to_string(),
      choices: field_choices,
    });
    (unique_schemas[0].clone(), String::new())
  } else {
    prompts.push(commands::Prompt::Select {
      field: "schema".to_string(),
      prompt: "Schema to create:".to_string(),
      choices: unique_schemas.clone(),
    });
    // Field will be resolved at execution time from the chosen schema
    (String::new(), String::new())
  };

  prompts.push(commands::Prompt::Input {
    field: "filename".to_string(),
    prompt: "Filename:".to_string(),
    default: Some("untitled".to_string()),
  });

  let title = if unique_schemas.len() == 1 {
    format!("Create new {} linking back here", unique_schemas[0])
  } else {
    "Create new file linking back here".to_string()
  };

  let args = CreateLinkedResourceArgs {
    schema,
    source_uri: params.text_document.uri.as_str().to_string(),
    line: params.range.start.line,
    character: params.range.start.character,
    insert_context: InsertContext::BackwardLink {
      field,
      source_schema: source_schema_name,
    },
    filename: String::new(),
    prompts,
  };

  Some(CodeAction {
    title,
    kind: Some(CodeActionKind::REFACTOR),
    command: Some(Command {
      title: "Create backward link".to_string(),
      command: commands::CREATE_LINKED_RESOURCE.to_string(),
      arguments: Some(vec![serde_json::to_value(args).ok()?]),
    }),
    ..Default::default()
  })
}

// Check if a field on the file's schema is computed
fn is_computed_field_on_file(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  field_name: &str,
) -> bool {
  let Some(schema_name) = get_file_schema_name(db, project, file) else {
    return false;
  };
  let scope = Scope::new(db, ScopeKind::Project(project));
  let schema_key = IStr::new(&schema_name);
  let Some(symbol) = members(db, scope)
    .value(db)
    .members
    .get(&schema_key)
    .copied()
  else {
    return false;
  };
  let Some(typ) = evaluate_typ(db, symbol).value(db).typ.clone() else {
    return false;
  };
  let Some(schema) = typ.as_td_schema_typ() else {
    return false;
  };
  let field_key = IStr::new(field_name);
  schema
    .value(db)
    .fields
    .get(&field_key)
    .is_some_and(|descriptor| descriptor.computed_func.is_some())
}

// Resolve the declared type of a mapping entry's value
fn resolve_entry_type<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
  entry: &RedNode,
) -> Option<TdTypEnum<'db>> {
  if is_in_mapping_value_position(node) {
    let entry_value = find_ancestor(node, SyntaxKind::YamlMappingEntryValue)?;
    if let Some(value_expr) = entry_value.children().find_map(Expr::cast) {
      let project_node = ProjectRedNode::new(project, file, value_expr.syntax().clone());
      if let Some(typ) = expected_node_typ(db, project_node).value(db).typ.as_ref() {
        return Some(typ.clone());
      }
    }
  }

  // Fall back to schema field lookup
  let key = YamlMappingEntry::cast(entry.clone())?.key()?;
  let mapping = find_ancestor(entry, SyntaxKind::YamlMapping)?;
  let schema_name = get_mapping_schema_name(&mapping)?;
  let scope = Scope::new(db, ScopeKind::Project(project));
  let symbol = *members(db, scope).value(db).members.get(&schema_name)?;
  let typ = evaluate_typ(db, symbol).value(db).typ.clone()?;
  let schema = typ.as_td_schema_typ()?;
  let prop = schema.value(db).fields.get(&key)?.clone();
  prop.field_typ.resolve(db)
}

// Extract schema name from a type, handling nullable and list wrappers
fn extract_schema_name(db: &TypedownDatabase, typ: &TdTypEnum) -> Option<String> {
  if typ.is_td_schema_typ() {
    return Some(typ.display_name(db));
  }
  if let Some(sum) = typ.as_td_sum_typ() {
    for member in &sum.value(db).members {
      if let Some(resolved) = member.resolve(db)
        && resolved.is_td_schema_typ()
      {
        return Some(resolved.display_name(db));
      }
    }
  }
  if let Some(list) = typ.as_td_list_typ() {
    let resolved = list.value(db).element_typ.clone()?.resolve(db)?;
    if resolved.is_td_schema_typ() {
      return Some(resolved.display_name(db));
    }
  }
  None
}

fn is_list_typed(db: &TypedownDatabase, typ: &TdTypEnum) -> bool {
  typ.is_td_list_typ()
    || typ.as_td_sum_typ().is_some_and(|sum| {
      sum
        .value(db)
        .members
        .iter()
        .any(|member| member.resolve(db).is_some_and(|typ| typ.is_td_list_typ()))
    })
}

// Get the _type schema name of the current file
fn get_file_schema_name(db: &TypedownDatabase, project: Project, file: File) -> Option<String> {
  let symbol = file_symbol(db, project, file).value(db).value?;
  if !matches!(symbol.value(db).kind, SymbolKind::UserDefinedResource(_, _)) {
    return None;
  }
  let root = parse_file(db, project, file).value(db).ast.node.clone();
  let mapping = SourceFile::cast(root)?.frontmatter()?.mapping()?;
  let type_value = mapping
    .entries()
    .find(|(key, _)| *key == IStr::constant_builtin_type())
    .map(|(_, value)| value)?;
  Some(type_value.syntax().text().as_str().trim().to_string())
}

// Find schemas with a field typed as the given schema name
// Returns (target_schema_name, field_name) pairs
fn find_schemas_with_field_typed_as(
  db: &TypedownDatabase,
  project: Project,
  source_schema: &str,
) -> Vec<(String, String)> {
  let scope = Scope::new(db, ScopeKind::Project(project));
  let mut results = vec![];

  for (name, symbol) in members(db, scope).value(db).members.iter() {
    if !matches!(symbol.value(db).kind, SymbolKind::UserDefinedSchema(..)) {
      continue;
    }
    let Some(typ) = evaluate_typ(db, *symbol).value(db).typ.clone() else {
      continue;
    };
    let Some(schema) = typ.as_td_schema_typ() else {
      continue;
    };

    for (field_name, descriptor) in &schema.value(db).fields {
      // Computed fields cannot be assigned on instances
      if descriptor.computed_func.is_some() {
        continue;
      }
      let field_references_source = descriptor
        .field_typ
        .resolve(db)
        .is_some_and(|field_typ| references_schema(db, &field_typ, source_schema));
      if field_references_source {
        results.push((name.as_str().to_string(), field_name.to_string()));
      }
    }
  }

  results.sort();
  results
}

// Check if a type references a schema by name (handles nullable and list wrappers)
fn references_schema(db: &TypedownDatabase, typ: &TdTypEnum, schema_name: &str) -> bool {
  if typ.is_td_schema_typ() && typ.display_name(db) == schema_name {
    return true;
  }
  if let Some(sum) = typ.as_td_sum_typ() {
    return sum.value(db).members.iter().any(|member| {
      member
        .resolve(db)
        .is_some_and(|typ| references_schema(db, &typ, schema_name))
    });
  }
  if let Some(list) = typ.as_td_list_typ() {
    return list
      .value(db)
      .element_typ
      .as_ref()
      .and_then(|lazy| lazy.resolve(db))
      .is_some_and(|typ| references_schema(db, &typ, schema_name));
  }
  false
}

fn extract_text_from_rope(rope: &Rope, range: &lsp_types::Range) -> String {
  let start_line = range.start.line as usize;
  let end_line = range.end.line as usize;
  if start_line >= rope.len_lines() || end_line >= rope.len_lines() {
    return String::new();
  }
  let start_offset = rope.line_to_char(start_line) + range.start.character as usize;
  let end_offset = rope.line_to_char(end_line) + range.end.character as usize;
  if start_offset >= rope.len_chars() || end_offset > rope.len_chars() {
    return String::new();
  }
  rope.slice(start_offset..end_offset).to_string()
}

#[cfg(test)]
mod tests;
