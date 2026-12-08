use super::super::export_component_resources;
use crate::tests::utils::fixture::load_vault_fixture;

#[test]
fn export_should_extracts_component_resources_from_flashcard_container() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "flashcard_resource.td");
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
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "flashcard_with_markdown.td");
  let resources = export_component_resources(&db, project, file);
  assert_eq!(resources.len(), 1);
  let resource = &resources[0];

  let question = resource
    .fields
    .get("question")
    .expect("should have question");
  assert!(
    question.contains("<strong>"),
    "question should contain HTML bold tag, got: {question}"
  );

  let answer = resource.fields.get("answer").expect("should have answer");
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
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "flashcard_resource.td");
  let resources = export_component_resources(&db, project, file);
  assert_eq!(resources.len(), 1);
  let resource = &resources[0];

  let question = resource
    .fields
    .get("question")
    .expect("should have question");
  // Plain text should still work, just wrapped in <p>
  assert!(
    question.contains("capital of France"),
    "plain question should contain text, got: {question}"
  );

  let answer = resource.fields.get("answer").expect("should have answer");
  assert!(
    answer.contains("Paris"),
    "plain answer should contain text, got: {answer}"
  );
}

#[test]
fn export_should_extracts_deck_prop_from_flashcard_container() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "flashcard_with_deck.td");
  let resources = export_component_resources(&db, project, file);
  assert_eq!(resources.len(), 1);
  let resource = &resources[0];
  assert_eq!(
    resource.fields.get("deck").map(String::as_str),
    Some("Biology"),
    "should extract deck prop value"
  );
  assert!(resource.fields.contains_key("question"));
  assert!(resource.fields.contains_key("answer"));
}
