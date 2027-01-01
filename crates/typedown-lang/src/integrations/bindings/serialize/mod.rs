//! Serialize Typedown objects to JSON (_type-tagged)

use typedown_types::istr::IStr;
#[cfg(test)]
mod tests;

use typedown_incremental::{DependencyId, QueryDependencyId};
use typedown_types::HashSet;
use typedown_types::either::Either;

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_node::evaluate_node;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::types::derived::obj_system::{TdRuntimeObj, TdStaticTyp};
use crate::db::types::{FileHandle, LazyTyp, Project, ProjectRedNode, TdObjEnum, TdTypEnum};

use super::file_ref::resolve_file_ref;

/// Evaluate a lazy field (either a deferred AST node or an already-evaluated object)
pub fn evaluate_lazy_field<'db>(
  db: &'db TypedownDatabase,
  field: Either<ProjectRedNode, TdObjEnum<'db>>,
) -> Option<TdObjEnum<'db>> {
  match field {
    Either::Right(obj) => Some(obj),
    Either::Left(project_node) => {
      let file_scope = get_file_runtime_scope(db, project_node.project, project_node.file);
      evaluate_node(db, project_node, file_scope)
        .value(db)
        .value
        .clone()
    }
  }
}

/// Serialize a FileHandle to a JSON object
pub fn serialize_handle(handle: &FileHandle) -> serde_json::Value {
  let meta = handle.metadata();
  let metadata = serde_json::json!({
    "mtime": meta.mtime_epoch_secs(),
    "ctime": meta.ctime_epoch_secs(),
  });
  match handle {
    FileHandle::Path(path, _) => serde_json::json!({
      "type": "path",
      "path": path.to_string_lossy(),
      "metadata": metadata,
    }),
    FileHandle::Content(path, content, _) => serde_json::json!({
      "type": "content",
      "path": path.to_string_lossy(),
      "content": content,
      "metadata": metadata,
    }),
  }
}

pub fn serialize_value(
  db: &TypedownDatabase,
  project: Project,
  obj: &TdObjEnum,
) -> serde_json::Value {
  serialize(db, project, obj, &mut HashSet::default(), false)
}

fn serialize(
  db: &TypedownDatabase,
  project: Project,
  obj: &TdObjEnum,
  visiting: &mut HashSet<DependencyId>,
  nested: bool,
) -> serde_json::Value {
  match obj {
    TdObjEnum::TdNullObj(_) => serde_json::Value::Null,
    TdObjEnum::TdBoolObj(bool_obj) => serde_json::Value::Bool(bool_obj.value(db).value),

    TdObjEnum::TdNumberObj(number_obj) => {
      let value = number_obj.value(db).value;
      if value.is_nan() {
        serde_json::json!({"_type": "nan"})
      } else if value == f64::INFINITY {
        serde_json::json!({"_type": "inf"})
      } else if value == f64::NEG_INFINITY {
        serde_json::json!({"_type": "-inf"})
      } else {
        serde_json::Value::Number(serde_json::Number::from_f64(value).unwrap())
      }
    }

    TdObjEnum::TdStringObj(string_obj) => {
      serde_json::Value::String(string_obj.value(db).value.as_str().to_string())
    }

    TdObjEnum::TdMathObj(math_obj) => {
      serde_json::json!({"_type": "math", "value": math_obj.value(db).value.as_str()})
    }
    TdObjEnum::TdDateObj(date) => {
      serde_json::json!({"_type": "date", "value": date.value(db).value.as_str()})
    }
    TdObjEnum::TdDateTimeObj(datetime) => {
      serde_json::json!({"_type": "datetime", "value": datetime.value(db).value.as_str()})
    }
    TdObjEnum::TdTimeObj(time) => {
      serde_json::json!({"_type": "time", "value": time.value(db).value.as_str()})
    }

    TdObjEnum::TdIconObj(icon_obj) => serde_json::json!({
      "_type": "icon",
      "name": icon_obj.value(db).name.as_str(),
      "lucide_name": icon_obj.value(db).lucide_name.as_str(),
    }),

    TdObjEnum::TdListObj(list) => {
      let count = list.value(db).items.len();
      let mut items = Vec::with_capacity(count);
      for index in 0..count {
        match list.get(db, index) {
          Some(item) => items.push(serialize(db, project, &item, visiting, true)),
          None => items.push(serde_json::Value::Null),
        }
      }
      serde_json::Value::Array(items)
    }

    TdObjEnum::TdDictObj(dict) => {
      let mut map = serde_json::Map::new();
      for (key, entry) in &dict.value(db).entries {
        if let Some(item) = evaluate_lazy_field(db, entry.clone()) {
          map.insert(
            key.as_str().to_string(),
            serialize(db, project, &item, visiting, true),
          );
        }
      }
      serde_json::Value::Object(map)
    }

    TdObjEnum::TdSchemaObj(schema_obj) => {
      let schema_name = schema_obj.value(db).schema.display_name(db);

      // $ref for nested file-scoped objects when project is available
      if nested
        && let Some(symbol) = schema_obj.value(db).file_symbol
        && let Some(resolved) = resolve_file_ref(db, project, &symbol)
      {
        let icon = schema_obj
          .get_builtin_field(db, IStr::constant_builtin_icon())
          .and_then(|obj| {
            obj
              .as_td_icon_obj()
              .map(|icon| icon.value(db).lucide_name.as_str().to_string())
          });
        let mut ref_obj = serde_json::json!({
          "$kind": "ref",
          "schema": schema_name,
          "$ref": { "url": resolved.url, "name": resolved.name }
        });
        if let Some(icon_name) = icon {
          ref_obj["$ref"]["icon"] = serde_json::json!({ "name": icon_name });
        }
        return ref_obj;
      }

      let id = schema_obj.as_id();
      if !visiting.insert(id) {
        return serde_json::json!({"$kind": "ref", "schema": schema_name});
      }
      let mut fields = serialize_object_fields(
        db,
        project,
        schema_obj.value(db).builtins.clone(),
        std::iter::empty(),
        visiting,
      );
      for (key, value) in schema_obj.all_fields(db) {
        fields.insert(
          key.as_str().to_string(),
          serialize(db, project, &value, visiting, true),
        );
      }
      visiting.remove(&id);
      serde_json::json!({
        "_type": "schema",
        "schema": schema_name,
        "fields": serde_json::Value::Object(fields),
      })
    }

    TdObjEnum::TdProductObj(product) => {
      let typ_name = product.value(db).product_typ.display_name(db);

      if nested
        && true // project always present
        && let Some(symbol) = product.value(db).file_symbol
        && let Some(resolved) = resolve_file_ref(db, project, &symbol)
      {
        let icon = product
          .get_builtin_field(db, IStr::constant_builtin_icon())
          .and_then(|obj| {
            obj
              .as_td_icon_obj()
              .map(|icon| icon.value(db).lucide_name.as_str().to_string())
          });
        let mut ref_obj = serde_json::json!({
          "$kind": "ref",
          "type": typ_name,
          "$ref": { "url": resolved.url, "name": resolved.name }
        });
        if let Some(icon_name) = icon {
          ref_obj["$ref"]["icon"] = serde_json::json!({ "name": icon_name });
        }
        return ref_obj;
      }

      let id = product.as_id();
      if !visiting.insert(id) {
        return serde_json::json!({"$kind": "ref", "type": typ_name});
      }
      let fields = serialize_object_fields(
        db,
        project,
        product.value(db).builtins.clone(),
        product.value(db).fields.clone(),
        visiting,
      );
      visiting.remove(&id);
      serde_json::json!({
        "_type": "product",
        "fields": serde_json::Value::Object(fields),
      })
    }

    TdObjEnum::TdBlobObj(blob) => {
      let format = blob.value(db).asset_kind.as_format_str();
      let format_str = format.as_str();
      let file = blob.value(db).file;

      if nested
        && true // project always present
        && let Some(symbol) = file_symbol(db, project, file).value(db).value
        && let Some(resolved) = resolve_file_ref(db, project, &symbol)
      {
        return serde_json::json!({
          "$kind": "ref",
          "$ref": { "url": resolved.url, "name": resolved.name, "format": format_str }
        });
      }

      let handle = serialize_handle(&file.value(db).handle);
      serde_json::json!({"_type": "blob", "format": format_str, "handle": handle})
    }

    TdObjEnum::TdTypObj(typ) => serialize_typ(db, typ),

    _ => serde_json::Value::Null,
  }
}

/// Serialize builtins and fields from a schema or product object into a JSON map
fn serialize_object_fields<'db, K: AsRef<str>>(
  db: &'db TypedownDatabase,
  project: Project,
  builtins: impl IntoIterator<Item = (K, Either<ProjectRedNode, TdObjEnum<'db>>)>,
  fields: impl IntoIterator<Item = (K, Either<ProjectRedNode, TdObjEnum<'db>>)>,
  visiting: &mut HashSet<DependencyId>,
) -> serde_json::Map<String, serde_json::Value> {
  let mut map = serde_json::Map::new();
  for (key, entry) in builtins.into_iter().chain(fields) {
    if let Some(item) = evaluate_lazy_field(db, entry) {
      map.insert(
        key.as_ref().to_string(),
        serialize(db, project, &item, visiting, true),
      );
    }
  }
  map
}

/// Serialize a type to its canonical JSON representation
/// Uses `$kind: "type"` as the envelope with JSON Schema-compatible fields inside
pub fn serialize_typ(db: &TypedownDatabase, typ: &TdTypEnum) -> serde_json::Value {
  fn serialize_typ_helper(
    db: &TypedownDatabase,
    typ: &TdTypEnum,
    visiting: &mut HashSet<DependencyId>,
  ) -> serde_json::Value {
    match typ {
      TdTypEnum::TdNullTyp(_) => serde_json::json!({"$kind": "type", "type": "null"}),
      TdTypEnum::TdBoolTyp(_) => serde_json::json!({"$kind": "type", "type": "boolean"}),
      TdTypEnum::TdNumberTyp(_) => serde_json::json!({"$kind": "type", "type": "number"}),
      TdTypEnum::TdStringTyp(_) => serde_json::json!({"$kind": "type", "type": "string"}),
      TdTypEnum::TdMathTyp(_) => serde_json::json!({"$kind": "type", "type": "math"}),
      TdTypEnum::TdDateTyp(_) => serde_json::json!({"$kind": "type", "type": "date"}),
      TdTypEnum::TdDateTimeTyp(_) => serde_json::json!({"$kind": "type", "type": "datetime"}),
      TdTypEnum::TdTimeTyp(_) => serde_json::json!({"$kind": "type", "type": "time"}),
      TdTypEnum::TdListTyp(list) => {
        if let Some(element) = list.element(db) {
          let items = serialize_lazy_typ(db, &element, visiting);
          serde_json::json!({"$kind": "type", "type": "array", "items": items})
        } else {
          serde_json::json!({"$kind": "type", "type": "array"})
        }
      }
      TdTypEnum::TdDictTyp(dict) => {
        if let Some(val) = dict.value(db).value_typ.as_ref() {
          let additional = serialize_lazy_typ(db, val, visiting);
          serde_json::json!({"$kind": "type", "type": "object", "additionalProperties": additional})
        } else {
          serde_json::json!({"$kind": "type", "type": "object", "additionalProperties": true})
        }
      }
      TdTypEnum::TdSumTyp(sum) => {
        let mut members_lazy: Vec<_> = sum.value(db).members.iter().cloned().collect();
        members_lazy.sort_by(|left_member, right_member| {
          left_member
            .resolve(db)
            .map(|typ| typ.display_name(db))
            .cmp(&right_member.resolve(db).map(|typ| typ.display_name(db)))
        });
        let any_of: Vec<_> = members_lazy
          .iter()
          .map(|member| serialize_lazy_typ(db, member, visiting))
          .collect();
        serde_json::json!({"$kind": "type", "anyOf": any_of})
      }
      TdTypEnum::TdSchemaTyp(schema) => {
        // Serialize as a schema reference by name, properties are looked up from the live schema on deserialization rather than embedded inline
        serde_json::json!({"$kind": "type", "type": "schema", "name": schema.value(db).name.as_str()})
      }
      TdTypEnum::TdProductTyp(product) => {
        let mut properties = serde_json::Map::new();
        for (name, lazy) in product.value(db).fields.clone() {
          properties.insert(
            name.as_str().to_string(),
            serialize_lazy_typ(db, &lazy, visiting),
          );
        }
        let mut obj = serde_json::Map::new();
        obj.insert("$kind".into(), serde_json::json!("type"));
        obj.insert("type".into(), serde_json::json!("object"));
        if let Some(name) = product.value(db).name.clone() {
          obj.insert(
            "name".into(),
            serde_json::Value::String(name.as_str().to_string()),
          );
        }
        obj.insert("properties".into(), serde_json::Value::Object(properties));
        serde_json::Value::Object(obj)
      }
      _ => serde_json::json!({"$kind": "type", "type": typ.display_name(db)}),
    }
  }

  fn serialize_lazy_typ(
    db: &TypedownDatabase,
    lazy: &LazyTyp,
    visiting: &mut HashSet<DependencyId>,
  ) -> serde_json::Value {
    match lazy.resolve(db) {
      Some(typ) => serialize_typ_helper(db, &typ, visiting),
      None => serde_json::json!({"$kind": "type", "type": "unknown"}),
    }
  }

  serialize_typ_helper(db, typ, &mut HashSet::default())
}
