use super::super::export_component_resources;
use crate::tests::utils::fixture::load_local_vault;
use serde_json::json;

#[test]
fn export_should_extracts_component_resources_from_flashcard_container() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "flashcard_resource.td");
  let resources = export_component_resources(&db, project, file);
  assert_eq!(resources.len(), 1, "should extract one flashcard resource");
  let resource = &resources[0];
  assert_eq!(resource.component_type, "Flashcard");
  assert!(
    resource.fields.contains_key("question"),
    "should have a question field"
  );
  assert!(
    resource.fields.contains_key("answer"),
    "should have an answer field"
  );
}

#[test]
fn export_should_resource_slot_fields_contain_html() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "flashcard_with_markdown.td");
  let resources = export_component_resources(&db, project, file);
  assert_eq!(resources.len(), 1);
  let resource = &resources[0];

  let question = resource
    .fields
    .get("question")
    .and_then(|value| value.as_str())
    .expect("should have question string");
  assert!(
    question.contains("<strong>"),
    "question should contain HTML bold tag, got: {question}"
  );

  let answer = resource
    .fields
    .get("answer")
    .and_then(|value| value.as_str())
    .expect("should have answer string");
  assert!(
    answer.contains("<ul>") || answer.contains("<li>"),
    "answer should contain HTML list tags, got: {answer}"
  );
  assert!(
    answer.contains("<em>"),
    "answer should contain HTML italic tag, got: {answer}"
  );
}

#[test]
fn export_should_resource_plain_text_fields_still_work() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "flashcard_resource.td");
  let resources = export_component_resources(&db, project, file);
  assert_eq!(resources.len(), 1);
  let resource = &resources[0];

  let question = resource
    .fields
    .get("question")
    .and_then(|value| value.as_str())
    .expect("should have question string");
  // Plain text should still work, just wrapped in <p>
  assert!(
    question.contains("capital of France"),
    "plain question should contain text, got: {question}"
  );

  let answer = resource
    .fields
    .get("answer")
    .and_then(|value| value.as_str())
    .expect("should have answer string");
  assert!(
    answer.contains("Paris"),
    "plain answer should contain text, got: {answer}"
  );
}

#[test]
fn export_should_extracts_deck_prop_from_flashcard_container() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "flashcard_with_deck.td");
  let resources = export_component_resources(&db, project, file);
  assert_eq!(resources.len(), 1);
  let resource = &resources[0];
  assert_eq!(
    resource.fields.get("deck"),
    Some(&serde_json::Value::String("Biology".to_string())),
    "should extract deck prop value"
  );
  assert!(resource.fields.contains_key("question"));
  assert!(resource.fields.contains_key("answer"));
}

#[test]
fn export_should_extract_array_deck_prop_as_json_array() {
  let (db, project, file) =
    load_local_vault(file!(), "fixture", "flashcard_with_array_deck.td");
  let resources = export_component_resources(&db, project, file);
  assert_eq!(resources.len(), 1);
  let resource = &resources[0];
  assert_eq!(
    resource.fields.get("deck"),
    Some(&json!(["Git", "CS"])),
    "array deck prop should be a JSON array, not a JSON-encoded string"
  );
}
