//! Runtime object rendering helpers for tests

use std::collections::HashSet;

use typedown_incremental::DependencyId;
use typedown_types::either::Either;

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_node::evaluate_node;
use crate::db::derived::get_builtin_typs::get_func_typ;
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::types::ProjectRedNode;
use crate::db::types::derived::obj_system::{TdRuntimeObj, TdStaticTyp};
use crate::db::types::{TdObjEnum, TdTypEnum};
use crate::tests::utils::typ::format_typ;

// Render a runtime object deterministically, with cycle protection via visiting set
pub fn render_obj(
  db: &TypedownDatabase,
  obj: &TdObjEnum<'_>,
  visiting: &mut HashSet<DependencyId>,
  sort_lists: bool,
) -> String {
  match obj {
    TdObjEnum::TdStringObj(value) => format!("{:?}", value.value(db).value),
    TdObjEnum::TdNumberObj(value) => {
      let number = value.value(db).value;
      if number == 0.0 {
        "0".to_string()
      } else {
        number.to_string()
      }
    }
    TdObjEnum::TdBoolObj(value) => value.value(db).value.to_string(),
    TdObjEnum::TdNullObj(_) => "null".to_string(),
    TdObjEnum::TdMathObj(value) => format!("math({:?})", value.value(db).value),
    TdObjEnum::TdDateObj(value) => format!("date({:?})", value.value(db).value),
    TdObjEnum::TdDateTimeObj(value) => format!("datetime({:?})", value.value(db).value),
    TdObjEnum::TdTimeObj(value) => format!("time({:?})", value.value(db).value),
    TdObjEnum::TdIconObj(value) => format!("icon({:?})", value.value(db).lucide_name.clone()),
    TdObjEnum::TdBlobObj(value) => {
      let format_str = value
        .get_owned_field(db, "format")
        .and_then(|field| {
          field
            .as_td_string_obj()
            .map(|string| string.value(db).value.clone())
        })
        .unwrap_or_default();
      format!("blob(format={format_str:?})")
    }
    TdObjEnum::TdFuncObj(value) => {
      let func_typ: TdTypEnum = get_func_typ(db, value.value(db).signature).get().into();
      format!("func({})", func_typ.display_name(db))
    }
    TdObjEnum::TdTypObj(typ) => format!("type({})", format_typ(db, typ)),
    TdObjEnum::TdListObj(list) => {
      let mut items = Vec::new();
      for item in &list.value(db).items {
        let rendered = render_either_obj(db, item.clone(), visiting, sort_lists);
        items.push(rendered);
      }
      if sort_lists {
        items.sort();
      }
      format!("[{}]", items.join(", "))
    }
    TdObjEnum::TdDictObj(dict) => {
      let mut entries = Vec::new();
      for (key, entry) in &dict.value(db).entries {
        let rendered = render_either_obj(db, entry.clone(), visiting, sort_lists);
        entries.push(format!("{key}: {rendered}"));
      }
      if entries.is_empty() {
        "{}".to_string()
      } else {
        format!("{{ {} }}", entries.join(", "))
      }
    }
    TdObjEnum::TdProductObj(product) => {
      let object_id = obj.as_id();
      if !visiting.insert(object_id) {
        return format!(
          "<cycle: product({})>",
          product.value(db).product_typ.display_name(db)
        );
      }
      let mut lines = Vec::new();
      for (key, entry) in &product.value(db).builtins {
        let rendered = render_either_obj(db, entry.clone(), visiting, sort_lists);
        lines.push(indent_field(key.as_str(), &rendered));
      }
      for (key, entry) in &product.value(db).fields {
        let rendered = render_either_obj(db, entry.clone(), visiting, sort_lists);
        lines.push(indent_field(key.as_str(), &rendered));
      }
      visiting.remove(&object_id);
      if lines.is_empty() {
        format!(
          "product({}) {{}}",
          product.value(db).product_typ.clone().display_name(db)
        )
      } else {
        format!(
          "product({}) {{
{}
}}",
          product.value(db).product_typ.clone().display_name(db),
          lines.join("\n")
        )
      }
    }
    TdObjEnum::TdSchemaObj(schema_obj) => {
      let object_id = obj.as_id();
      if !visiting.insert(object_id) {
        return format!("<cycle: {}>", schema_obj.value(db).schema.display_name(db));
      }
      let mut lines = Vec::new();
      for key in schema_obj.value(db).builtins.clone().keys() {
        if let Some(builtin_value) = schema_obj.get_builtin_field(db, key.as_str()) {
          let rendered = render_obj(db, &builtin_value, visiting, sort_lists);
          lines.push(indent_field(key.as_str(), &rendered));
        }
      }
      for (key, field_value) in schema_obj.all_fields(db) {
        let rendered = render_obj(db, &field_value, visiting, sort_lists);
        lines.push(indent_field(key.as_str(), &rendered));
      }
      visiting.remove(&object_id);
      if lines.is_empty() {
        format!("{} {{}}", schema_obj.value(db).schema.display_name(db))
      } else {
        format!(
          "{} {{
{}
}}",
          schema_obj.value(db).schema.display_name(db),
          lines.join("\n")
        )
      }
    }
    TdObjEnum::TdVaultObj(_) => "vault".to_string(),
    TdObjEnum::TdNodeSetObj(_) => "node_set".to_string(),
  }
}

fn render_either_obj<'db>(
  db: &'db TypedownDatabase,
  entry: Either<ProjectRedNode, TdObjEnum<'db>>,
  visiting: &mut HashSet<DependencyId>,
  sort_lists: bool,
) -> String {
  match entry {
    Either::Right(obj) => render_obj(db, &obj, visiting, sort_lists),
    Either::Left(node) => {
      let scope = get_file_runtime_scope(db, node.project, node.file).get();
      match evaluate_node(db, node, scope)
        .get()
        .value(db)
        .value
        .as_ref()
      {
        Some(evaluated) => render_obj(db, evaluated, visiting, sort_lists),
        None => "<unevaluated>".to_string(),
      }
    }
  }
}

fn indent_field(key: &str, rendered: &str) -> String {
  if !rendered.contains('\n') {
    return format!("  {key}: {rendered}");
  }
  let mut lines = rendered.lines();
  let first = lines.next().unwrap_or_default();
  let mut result = vec![format!("  {key}: {first}")];
  for line in lines {
    result.push(format!("  {line}"));
  }
  result.join("\n")
}
