use super::utils::get_inlay_hints_snapshot;

/* Frontmatter Inlay Hints */

// Frontmatter fref call displays target resource label as an inlay hint
#[test]
fn inlay_hint_should_show_target_label_after_frontmatter_fref() {
  let output = get_inlay_hints_snapshot(
    r#"---
_type: Person
name: "Bob"
friend: fref("alice.td")
---
"#,
  );
  assert_eq!(output, r#"[3:24] (PARAMETER) Alice Chen"#);
}
