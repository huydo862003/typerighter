use super::utils::get_prepare_rename_snapshot;

/* Prepare Rename Targets */

// Identifier in _type position returns exact identifier range
#[test]
fn prepare_rename_should_return_identifier_range_in_type_field() {
  let output = get_prepare_rename_snapshot(
    r#"---
_type: |Person
name: Alice
---
"#,
  );
  assert_eq!(output, r#"[1:7-1:13] "Person""#);
}

// Fref returns the inner path string range without surrounding quotes
#[test]
fn prepare_rename_should_return_inner_path_range_for_fref() {
  let output = get_prepare_rename_snapshot(
    r#"---
_type: Person
name: fref("|alice.td")
---
"#,
  );
  assert_eq!(output, r#"[2:12-2:20] "alice.td""#);
}

// Interpolated fref argument is not renameable
#[test]
fn prepare_rename_should_reject_interpolated_fref_argument() {
  let output = get_prepare_rename_snapshot(
    r#"---
_type: Person
name: fref("|${name}.td")
---
"#,
  );
  assert_eq!(output, r#"NONE"#);
}

// Cursor on heading text returns the heading text range
#[test]
fn prepare_rename_should_return_heading_text_range() {
  let output = get_prepare_rename_snapshot(
    r#"---
_type: Person
name: Alice
---

## My |Heading

Some text.
"#,
  );
  assert_eq!(output, r#"[5:3-5:13] "My Heading""#);
}

// Cursor on a block identifier returns the identifier range without leading caret
#[test]
fn prepare_rename_should_return_block_identifier_range_without_caret() {
  let output = get_prepare_rename_snapshot(
    r#"---
_type: Person
name: Alice
---

Some paragraph. ^my-|block

"#,
  );
  assert_eq!(output, r#"[5:17-5:25] "my-block""#);
}

// Cursor outside any symbol returns NONE
#[test]
fn prepare_rename_should_ignore_cursor_outside_symbol() {
  let output = get_prepare_rename_snapshot(
    r#"|---
_type: Person
---
"#,
  );
  assert_eq!(output, r#"NONE"#);
}
