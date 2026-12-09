use super::utils::{get_forward_links_snapshot, setup_vault};

/* Forward Link Resolution */

// File referencing target via fref includes that target in forward links
#[test]
fn forward_links_should_include_fref_target_file() {
  let analysis = setup_vault(vec![
    ("note.td", "---\n_type: Note\ntitle: \"Rust\"\n---\n"),
    (
      "card.td",
      "---\n_type: Card\nsource: fref(\"/note.td\")\n---\n",
    ),
  ]);

  let output = get_forward_links_snapshot(&analysis, "card.td");
  assert_eq!(
    output,
    r#"/vault/_types/Card.td [0:0-0:0]
/vault/note.td [0:0-0:0]"#
  );
}

// Multiple target files are returned sorted by URI
#[test]
fn forward_links_should_return_multiple_targets_sorted() {
  let analysis = setup_vault(vec![
    ("a.td", "---\n_type: Note\ntitle: \"A\"\n---\n"),
    ("b.td", "---\n_type: Note\ntitle: \"B\"\n---\n"),
    (
      "index.td",
      "---\n_type: Note\ntitle: \"Index\"\n---\n\nSee ${fref(\"/b.td\")} and ${fref(\"/a.td\")}.\n",
    ),
  ]);

  let output = get_forward_links_snapshot(&analysis, "index.td");
  assert_eq!(
    output,
    r#"/vault/_types/Note.td [0:0-0:0]
/vault/a.td [0:0-0:0]
/vault/b.td [0:0-0:0]"#
  );
}

// Self-references are excluded from forward links
#[test]
fn forward_links_should_exclude_self_references() {
  let analysis = setup_vault(vec![(
    "note.td",
    "---\n_type: Note\ntitle: \"Self\"\n---\n\n${fref(\"note.td\")}\n",
  )]);

  let output = get_forward_links_snapshot(&analysis, "note.td");
  assert_eq!(output, r#"/vault/_types/Note.td [0:0-0:0]"#);
}

// Plain markdown file without any references returns NONE
#[test]
fn forward_links_should_be_empty_for_plain_markdown_file() {
  let analysis = setup_vault(vec![("plain.td", "Just plain markdown.\n")]);
  let output = get_forward_links_snapshot(&analysis, "plain.td");
  assert_eq!(output, r#"NONE"#);
}

// Multiple references to the same target file are deduplicated
#[test]
fn forward_links_should_deduplicate_multiple_references_to_same_file() {
  let analysis = setup_vault(vec![
    ("note.td", "---\n_type: Note\ntitle: \"Note\"\n---\n"),
    (
      "card.td",
      "---\n_type: Card\nsource: fref(\"/note.td\")\n---\n\nSee ${fref(\"/note.td\")}\n",
    ),
  ]);

  let output = get_forward_links_snapshot(&analysis, "card.td");
  assert_eq!(
    output,
    r#"/vault/_types/Card.td [0:0-0:0]
/vault/note.td [0:0-0:0]"#
  );
}

// Nonexistent source file returns NONE
#[test]
fn forward_links_should_be_empty_for_nonexistent_source_file() {
  let analysis = setup_vault(vec![]);
  let output = get_forward_links_snapshot(&analysis, "does_not_exist.td");
  assert_eq!(output, r#"NONE"#);
}
