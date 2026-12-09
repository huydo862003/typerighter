use super::utils::get_document_symbols_snapshot;

/* Document Symbol Extraction */

// Markdown headings are returned as MODULE document symbols with heading level details
#[test]
fn document_symbol_should_return_headings_as_module_symbols() {
  let output = get_document_symbols_snapshot(
    r#"---
_type: schema
---

## Introduction

Some text.

## Conclusion

More text.
"#,
  );
  assert_eq!(
    output,
    r#"[MODULE] Introduction (H2) [4:0-1:11]
[MODULE] Conclusion (H2) [8:0-1:9]"#
  );
}

// Block identifiers are returned as KEY document symbols with leading caret
#[test]
fn document_symbol_should_return_block_identifiers_as_key_symbols() {
  let output = get_document_symbols_snapshot(
    r#"---
_type: schema
---

A paragraph. ^first-block

Another paragraph. ^second-block
"#,
  );
  assert_eq!(
    output,
    r#"[KEY] ^first-block [4:13-1:8]
[KEY] ^second-block [6:19-1:9]"#
  );
}

// File without headings or block identifiers returns NONE
#[test]
fn document_symbol_should_be_empty_when_no_headings_or_block_identifiers_exist() {
  let output = get_document_symbols_snapshot(
    r#"---
_type: schema
---
"#,
  );
  assert_eq!(output, r#"NONE"#);
}
