use super::utils::*;
use lsp_types::CodeActionKind;

/* code action kind filtering */

// Requesting only refactor actions filters out quickfix schema initialization actions
#[test]
fn code_action_should_filter_actions_by_requested_kind() {
  let (analysis, uri) = setup("---\n---\n");
  let params = make_params_with_only(uri, 0, 0, vec![CodeActionKind::REFACTOR]);
  let output = get_code_action_snapshot(&analysis, params);
  assert_eq!(output, r#"NONE"#);
}
