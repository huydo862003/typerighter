// Tracked query to load and parse the component contract from .typedown/components.json

use typedown_incremental::query_derived;

use crate::db::TypedownDatabase;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::types::{
  CustomComponentContractResult, CustomComponentProp, CustomComponentTyp, File, FileHandle,
  ResourceFieldKind, ResourceFieldSource,
};
use crate::integrations::json_schema::{is_optional, parse_json_schema, unwrap_optional};
use typedown_incremental::QueryDatabase;

#[query_derived]
pub fn get_component_contract<'db>(
  db: &'db TypedownDatabase,
  file: File,
) -> CustomComponentContractResult<'db> {
  let content = read_handle_content(&file.handle(db)).unwrap_or_default();
  CustomComponentContractResult::new(db, parse_contract_entries(db, &content))
}

// Read raw JSON from disk or editor buffer
fn read_handle_content(handle: &FileHandle) -> Option<String> {
  match handle {
    // Re-reads from disk on each call, but get_component_contract is memoized on the File input (which includes mtime), so this only runs when the contract file changes
    FileHandle::Path(path, _) => std::fs::read_to_string(path).ok(),
    FileHandle::Content(_, content, _) => Some(content.clone()),
  }
}

// Deserialize contract JSON, parse each prop's JSON Schema into a td type
pub(crate) fn parse_contract_entries(db: &TypedownDatabase, json: &str) -> Vec<CustomComponentTyp> {
  let Ok(map) = serde_json::from_str::<serde_json::Value>(json) else {
    return vec![];
  };
  let Some(obj) = map.as_object() else {
    return vec![];
  };

  obj
    .iter()
    .filter_map(|(name, entry)| {
      let source = entry.get("source")?.as_str()?.to_string();
      let props_obj = entry.get("props").and_then(|prop| prop.as_object());

      // None means props key is absent: skip prop validation for this component
      let props = props_obj.map(|prop| {
        prop
          .iter()
          .filter_map(|(prop_name, prop_entry)| {
            let schema = prop_entry.get("schema")?;
            let description = prop_entry
              .get("description")
              .and_then(|description| description.as_str())
              .map(String::from);

            let typ = parse_json_schema(db, schema)?;
            let required = !is_optional(db, &typ);
            let base = unwrap_optional(db, typ);
            Some(CustomComponentProp {
              name: prop_name.clone(),
              typ_name: base.display_name(db),
              required,
              description,
            })
          })
          .collect()
      });

      let slots = entry
        .get("slots")
        .and_then(|slot| slot.as_array())
        .map(|array| {
          array
            .iter()
            .filter_map(|value| value.as_str().map(String::from))
            .collect()
        })
        .unwrap_or_default();

      let deprecated = entry
        .get("deprecated")
        .and_then(|deprecated_entry| deprecated_entry.as_str())
        .map(String::from);

      let resource = entry
        .get("resource")
        .and_then(|resource_entry| resource_entry.get("fields"))
        .and_then(|fields| fields.as_object())
        .map(|fields| {
          fields
            .iter()
            .filter_map(|(key, value)| {
              let from_str = value.get("from")?.as_str()?;
              let name = value.get("name")?.as_str()?.to_string();
              let kind = match from_str {
                "slot" => ResourceFieldKind::Slot,
                "prop" => ResourceFieldKind::Prop,
                _ => return None,
              };
              Some((key.clone(), ResourceFieldSource { kind, name }))
            })
            .collect()
        });

      Some(CustomComponentTyp {
        name: name.clone(),
        source,
        props,
        slots,
        deprecated,
        resource,
      })
    })
    .collect()
}

#[cfg(test)]
mod tests;
