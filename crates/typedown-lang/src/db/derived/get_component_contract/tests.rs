use crate::db::derived::get_component_contract::parse_contract_entries;
use crate::db::types::ResourceFieldKind;
use crate::db::{QueryStorage, TypedownDatabase};

fn make_db() -> TypedownDatabase {
  TypedownDatabase {
    storage: QueryStorage::default(),
  }
}

/* parse_contract_entries */

#[test]
fn parse_empty_json() {
  let db = make_db();
  assert!(parse_contract_entries(&db, "{}").is_empty());
}

#[test]
fn parse_invalid_json() {
  let db = make_db();
  assert!(parse_contract_entries(&db, "not json").is_empty());
}

#[test]
fn parse_component_with_props() {
  let db = make_db();
  let json = r#"{"Chart":{"source":"./Chart.vue","props":{"data":{"schema":{"type":"array","items":{"type":"number"}}},"title":{"schema":{"type":["string","null"]}}}}}"#;
  let entries = parse_contract_entries(&db, json);
  assert_eq!(entries.len(), 1);
  let entry = &entries[0];
  assert_eq!(entry.name, "Chart");
  assert_eq!(entry.source, "./Chart.vue");
  let props = entry.props.as_ref().unwrap();
  assert_eq!(props.len(), 2);
  let data_prop = props.iter().find(|prop| prop.name == "data").unwrap();
  assert!(data_prop.required);
  let title_prop = props.iter().find(|prop| prop.name == "title").unwrap();
  assert!(!title_prop.required);
}

#[test]
fn parse_component_no_props() {
  let db = make_db();
  let json = r#"{"Toc":{"source":"./Toc.vue","props":{}}}"#;
  let entries = parse_contract_entries(&db, json);
  assert_eq!(entries.len(), 1);
  assert!(entries[0].props.as_ref().unwrap().is_empty());
}

#[test]
fn parse_skips_missing_source() {
  let db = make_db();
  assert!(parse_contract_entries(&db, r#"{"Bad":{"props":{}}}"#).is_empty());
}

#[test]
fn parse_component_without_props_key() {
  let db = make_db();
  let json = r#"{"Badge":{"source":"./Badge.vue"}}"#;
  let entries = parse_contract_entries(&db, json);
  assert_eq!(entries.len(), 1);
  assert!(entries[0].props.is_none());
}

#[test]
fn parse_component_with_slots() {
  let db = make_db();
  let json = r#"{"Flashcard":{"source":"./Flashcard.vue","props":{},"slots":["key"]}}"#;
  let entries = parse_contract_entries(&db, json);
  assert_eq!(entries[0].slots, vec!["key"]);
}

#[test]
fn parse_component_with_deprecated() {
  let db = make_db();
  let json =
    r#"{"OldWidget":{"source":"./OldWidget.vue","props":{},"deprecated":"use NewWidget"}}"#;
  let entries = parse_contract_entries(&db, json);
  assert_eq!(entries[0].deprecated.as_deref(), Some("use NewWidget"));
}

#[test]
fn parse_prop_description_stored() {
  let db = make_db();
  let json = r#"{"Alert":{"source":"./Alert.vue","props":{"kind":{"schema":{"type":"string"},"description":"The alert variant"}}}}"#;
  let entries = parse_contract_entries(&db, json);
  let prop = entries[0]
    .props
    .as_ref()
    .unwrap()
    .iter()
    .find(|prop| prop.name == "kind")
    .unwrap();
  assert_eq!(prop.description.as_deref(), Some("The alert variant"));
}

#[test]
fn parse_prop_without_description_is_none() {
  let db = make_db();
  let json = r#"{"Alert":{"source":"./Alert.vue","props":{"kind":{"schema":{"type":"string"}}}}}"#;
  let entries = parse_contract_entries(&db, json);
  let prop = entries[0]
    .props
    .as_ref()
    .unwrap()
    .iter()
    .find(|prop| prop.name == "kind")
    .unwrap();
  assert!(prop.description.is_none());
}

#[test]
fn parse_component_without_slots_defaults_empty() {
  let db = make_db();
  let json = r#"{"Chart":{"source":"./Chart.vue","props":{}}}"#;
  let entries = parse_contract_entries(&db, json);
  assert!(entries[0].slots.is_empty());
  assert!(entries[0].deprecated.is_none());
}

/* resource declaration */

#[test]
fn parse_component_with_resource_declaration() {
  let db = make_db();
  let json = r#"{"Flashcard":{"source":"./Flashcard.vue","props":{},"slots":["key"],"resource":{"fields":{"question":{"from":"slot","name":"default"},"answer":{"from":"slot","name":"key"}}}}}"#;
  let entries = parse_contract_entries(&db, json);
  let resource = entries[0].resource.as_ref().unwrap();
  assert_eq!(resource.len(), 2);
  let question = resource.get("question").unwrap();
  assert_eq!(question.kind, ResourceFieldKind::Slot);
  assert_eq!(question.name, "default");
  let answer = resource.get("answer").unwrap();
  assert_eq!(answer.kind, ResourceFieldKind::Slot);
  assert_eq!(answer.name, "key");
}

#[test]
fn parse_component_without_resource_is_none() {
  let db = make_db();
  let json = r#"{"Chart":{"source":"./Chart.vue","props":{}}}"#;
  let entries = parse_contract_entries(&db, json);
  assert!(entries[0].resource.is_none());
}
