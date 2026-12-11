//! Type rendering helpers for tests

use std::collections::HashSet;

use crate::db::TypedownDatabase;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::types::{LitValue, TdTypEnum, TypFn, TypResult};
use crate::tests::utils::diagnostic::{format_diagnostics, render_diagnostics_section};
use crate::tests::utils::obj::render_obj;

// Render a type deterministically (including schema hierarchy and field annotations)
pub fn render_typ(db: &TypedownDatabase, typ: &TdTypEnum<'_>) -> String {
  match typ {
    TdTypEnum::TdSchemaTyp(schema) => {
      let parent_name = schema
        .parent_typ(db)
        .map(|parent| parent.display_name(db))
        .unwrap_or_else(|| "none".to_string());
      let all_fields = schema.get_fields(db);
      let own_descriptors = schema.value(db).fields.clone();
      let mut lines = vec![
        format!("schema {}", schema.value(db).name.clone()),
        format!("parent: {parent_name}"),
      ];
      if all_fields.is_empty() {
        lines.push("fields: []".to_string());
      } else {
        lines.push("fields:".to_string());
        for (field_name, field_lazy) in all_fields {
          let field_typ_name = field_lazy
            .resolve(db)
            .map(|resolved| resolved.display_name(db))
            .unwrap_or_else(|| "<unresolved>".to_string());
          let mut annotations = String::new();
          if let Some(descriptor) = own_descriptors.get(&field_name) {
            if let Some(default_value) = &descriptor.default_value {
              let rendered_default = render_obj(db, default_value, &mut HashSet::new(), false);
              annotations.push_str(&format!(" [default={rendered_default}]"));
            }
            if descriptor.computed_func.is_some() {
              annotations.push_str(" [computed]");
            }
          }
          lines.push(format!("  {field_name}: {field_typ_name}{annotations}"));
        }
      }
      lines.join("\n")
    }
    _ => typ.display_name(db),
  }
}

// Render a TypResult into deterministic type + diagnostics text (evaluate style)
pub fn render_typ_result(db: &TypedownDatabase, result: &TypResult<'_>) -> String {
  let typ_section = match result.value(db).typ.clone() {
    Some(typ) => {
      let rendered = render_typ(db, &typ);
      if rendered.contains('\n') {
        format!("typ:\n{}", indent_block(&rendered, 2))
      } else {
        format!("typ: {rendered}")
      }
    }
    None => "typ: none".to_string(),
  };
  let diagnostics = result.value(db).diagnostics.clone();
  format!(
    "{typ_section}\n{}",
    render_diagnostics_section(&diagnostics)
  )
}

// Format a type deterministically (typecheck style), distinguishing variable and parameterized kinds
pub fn format_typ(db: &TypedownDatabase, typ: &TdTypEnum) -> String {
  format_typ_inner(db, typ, 0)
}

fn format_typ_inner(db: &TypedownDatabase, typ: &TdTypEnum, depth: usize) -> String {
  if depth > 16 {
    return "<depth-limit>".to_string();
  }
  match typ {
    TdTypEnum::TdBoundVariableTyp(bound) => format!("bound({})", bound.display_name(db)),
    TdTypEnum::TdFreeVariableTyp(free) => format!("free({})", free.display_name(db)),
    TdTypEnum::TdExistentialVariableTyp(existential_var) => {
      format!("existential({})", existential_var.display_name(db))
    }
    TdTypEnum::TdProductTyp(product) => {
      if let Some(name) = product.value(db).name.clone() {
        return name;
      }
      let fields = product.value(db).fields.clone();
      if fields.is_empty() {
        return "{}".to_string();
      }
      let mut parts: Vec<String> = fields
        .iter()
        .filter_map(|(name, lazy)| {
          lazy
            .resolve(db)
            .map(|field_typ| format!("{}: {}", name, format_typ_inner(db, &field_typ, depth + 1)))
        })
        .collect();
      parts.sort();
      format!("{{ {} }}", parts.join(", "))
    }
    TdTypEnum::TdListTyp(list) => match list.element(db).and_then(|element| element.resolve(db)) {
      Some(element) => format!("list[{}]", format_typ_inner(db, &element, depth + 1)),
      None => "list".to_string(),
    },
    TdTypEnum::TdDictTyp(dict) => match (
      dict
        .value(db)
        .key_typ
        .as_ref()
        .and_then(|key| key.resolve(db)),
      dict
        .value(db)
        .value_typ
        .as_ref()
        .and_then(|value| value.resolve(db)),
    ) {
      (Some(key), Some(value)) => format!(
        "dict[{}, {}]",
        format_typ_inner(db, &key, depth + 1),
        format_typ_inner(db, &value, depth + 1)
      ),
      _ => "dict".to_string(),
    },
    TdTypEnum::TdSumTyp(sum) => {
      let mut parts: Vec<String> = sum
        .value(db)
        .members
        .clone()
        .iter()
        .filter_map(|member| {
          member
            .resolve(db)
            .map(|member_typ| format_typ_inner(db, &member_typ, depth + 1))
        })
        .collect();
      parts.sort();
      parts.join(" | ")
    }
    TdTypEnum::TdFuncTyp(func) => {
      let signature = func.value(db).signature;
      let params: Vec<String> = signature
        .value(db)
        .params
        .clone()
        .iter()
        .filter_map(|param| param.resolve(db))
        .map(|param| format_typ_inner(db, &param, depth + 1))
        .collect();
      let ret = signature
        .value(db)
        .ret
        .clone()
        .resolve(db)
        .map(|ret_typ| format_typ_inner(db, &ret_typ, depth + 1))
        .unwrap_or_else(|| "<none>".to_string());
      format!("fn({}) -> {}", params.join(", "), ret)
    }
    TdTypEnum::TdLitTyp(lit) => match lit.value(db).value.clone() {
      LitValue::Typ(inner) => format!("literal<{}>", format_typ_inner(db, &inner, depth + 1)),
      _ => lit.display_name(db),
    },
    TdTypEnum::TdMetatypeInstanceTyp(instance) => match instance.resolve_to_typ(db) {
      Some(resolved) => format_typ_inner(db, &resolved, depth + 1),
      None => format!(
        "metatype_instance<{}>",
        format_typ_inner(db, &instance.value(db).inner.clone(), depth + 1)
      ),
    },
    TdTypEnum::TdComputedTyp(computed) => match computed.try_resolve(db) {
      Some(resolved) => format_typ_inner(db, &resolved, depth + 1),
      None => {
        let computed_value = computed.value(db);
        let func_name = match computed_value.func {
          TypFn::Projection => "Projection",
          TypFn::Unwrap => "Unwrap",
        };
        let args: Vec<String> = computed_value
          .args
          .iter()
          .map(|arg| format_typ_inner(db, arg, depth + 1))
          .collect();
        format!("{}<{}>", func_name, args.join(", "))
      }
    },
    TdTypEnum::TdSchemaTyp(schema) => {
      let name = schema.value(db).name.clone();
      if name == "node_set"
        && let Some(to_list) = schema.value(db).vtable.get("to_list")
        && let Some(ret) = to_list
          .value(db)
          .signature
          .value(db)
          .ret
          .clone()
          .resolve(db)
        && let Some(list) = ret.as_td_list_typ()
        && let Some(element) = list.element(db).and_then(|lazy| lazy.resolve(db))
      {
        return format!("node_set<{}>", format_typ_inner(db, &element, depth + 1));
      }
      name
    }
    _ => typ.display_name(db),
  }
}

// Format a TypResult into a deterministic multiline snapshot string (typecheck style)
pub fn format_typ_result(db: &TypedownDatabase, result: &TypResult) -> String {
  let typ_line = match result.value(db).typ.clone() {
    Some(typ) => format!("type: {}", format_typ(db, &typ)),
    None => "type: <none>".to_string(),
  };
  let diagnostics_text = format_diagnostics(&result.value(db).diagnostics.clone());
  if diagnostics_text == "(no diagnostics)" {
    format!("{typ_line}\ndiagnostics: (none)")
  } else {
    let indented = diagnostics_text
      .lines()
      .map(|line| format!("  - {line}"))
      .collect::<Vec<_>>()
      .join("\n");
    format!("{typ_line}\ndiagnostics:\n{indented}")
  }
}

fn indent_block(text: &str, spaces: usize) -> String {
  let prefix = " ".repeat(spaces);
  text
    .lines()
    .map(|line| format!("{prefix}{line}"))
    .collect::<Vec<_>>()
    .join("\n")
}
