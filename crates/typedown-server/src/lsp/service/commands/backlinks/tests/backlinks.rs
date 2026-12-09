use super::utils::{get_backlinks_snapshot, setup};

/* Backlink Resolution */

// File referencing target via fref appears in backlinks
#[test]
fn backlinks_should_include_fref_referencing_file() {
  let analysis = setup(vec![
    (
      "notes/intro.td",
      r#"---
_type: Note
title: "Intro"
---

Introduction to the topic.
"#,
    ),
    (
      "flashcards/q1.td",
      r#"---
_type: Flashcard
source: fref("/notes/intro.td")
---
"#,
    ),
  ]);

  let output = get_backlinks_snapshot(&analysis, "notes/intro.td");
  assert_eq!(output, r#"/vault/flashcards/q1.td [2:14-2:29]"#);
}

// Multiple referencing files are returned sorted by URI
#[test]
fn backlinks_should_return_multiple_referencing_files_sorted() {
  let analysis = setup(vec![
    (
      "notes/intro.td",
      r#"---
_type: Note
title: "Intro"
---
"#,
    ),
    (
      "flashcards/a.td",
      r#"---
_type: Flashcard
source: fref("/notes/intro.td")
---
"#,
    ),
    (
      "flashcards/b.td",
      r#"---
_type: Flashcard
source: fref("/notes/intro.td")
---
"#,
    ),
  ]);

  let output = get_backlinks_snapshot(&analysis, "notes/intro.td");
  assert_eq!(
    output,
    r#"/vault/flashcards/a.td [2:14-2:29]
/vault/flashcards/b.td [2:14-2:29]"#
  );
}

// Self-references are excluded from backlinks
#[test]
fn backlinks_should_exclude_self_references() {
  let analysis = setup(vec![(
    "notes/intro.td",
    r#"---
_type: Note
title: "Intro"
---
"#,
  )]);

  let output = get_backlinks_snapshot(&analysis, "notes/intro.td");
  assert_eq!(output, r#"NONE"#);
}

// File with no referencing files returns NONE
#[test]
fn backlinks_should_be_empty_when_no_files_reference_target() {
  let analysis = setup(vec![(
    "notes/lonely.td",
    r#"---
_type: Note
title: "Lonely"
---
"#,
  )]);

  let output = get_backlinks_snapshot(&analysis, "notes/lonely.td");
  assert_eq!(output, r#"NONE"#);
}

// Multiple references from the same file are deduplicated to one entry
#[test]
fn backlinks_should_deduplicate_multiple_references_from_same_file() {
  let analysis = setup(vec![
    (
      "notes/intro.td",
      r#"---
_type: Note
title: "Intro"
---
"#,
    ),
    (
      "flashcards/q1.td",
      r#"---
_type: Flashcard
source: fref("/notes/intro.td")
---

See also: [intro](../notes/intro.td)
"#,
    ),
  ]);

  let output = get_backlinks_snapshot(&analysis, "notes/intro.td");
  assert_eq!(output, r#"/vault/flashcards/q1.td [2:14-2:29]"#);
}

// Nonexistent target file returns NONE
#[test]
fn backlinks_should_be_empty_for_nonexistent_target_file() {
  let analysis = setup(vec![]);
  let output = get_backlinks_snapshot(&analysis, "does-not-exist.td");
  assert_eq!(output, r#"NONE"#);
}
