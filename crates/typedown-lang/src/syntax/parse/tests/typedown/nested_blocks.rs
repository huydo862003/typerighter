use expect_test::expect;

use super::super::helpers::*;

// Container block nested inside a bullet list item
#[test]
fn parse_container_nested_in_bullet_list() {
  let input = "- item
  ::: info
  content here
  :::
";
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdBulletList
            (MdBulletListItem
              "-"
              " "
              (MdParagraph
                (MdText
                  "item"))
              "\n"
              (MdPrefix
                " "
                " ")
              (MdContainerBlock
                ":::"
                " "
                "info"
                "\n"
                (MdContainerSlot
                  (MdPrefix
                    " "
                    " ")
                  (MdParagraph
                    (MdText
                      "content"
                      " "
                      "here")))
                "\n"
                (MdPrefix
                  " "
                  " ")
                ":::")))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Container block nested inside an ordered list item
// 2-space indent: 1 for list prefix, 1 consumed by consume_md_indent
#[test]
fn parse_container_nested_in_ordered_list() {
  let input = "1. item
   ::: info
   content here
   :::
";
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdOrderedList
            (MdOrderedListItem
              "1"
              "."
              " "
              (MdParagraph
                (MdText
                  "item"))
              "\n"
              (MdPrefix
                " "
                " "
                " ")
              (MdContainerBlock
                ":::"
                " "
                "info"
                "\n"
                (MdContainerSlot
                  (MdPrefix
                    " "
                    " "
                    " ")
                  (MdParagraph
                    (MdText
                      "content"
                      " "
                      "here")))
                "\n"
                (MdPrefix
                  " "
                  " "
                  " ")
                ":::")))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Container closing fence at wrong indentation should not hang the parser
#[test]
fn parse_container_misindented_closing_fence() {
  let input = "- Item one.
  ::: details Title
  Content.
:::
- Item two.
";
  let (ast, diagnostics) = parse(input);
  let tree = render_tree(&ast);
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdBulletList
            (MdBulletListItem
              "-"
              " "
              (MdParagraph
                (MdText
                  "Item"
                  " "
                  "one"
                  "."))
              "\n"
              (MdPrefix
                " "
                " ")
              (MdContainerBlock
                ":::"
                " "
                "details"
                " "
                "Title"
                "\n"
                (MdContainerSlot
                  (MdPrefix
                    " "
                    " ")
                  (MdParagraph
                    (MdText
                      "Content"
                      ".")))
                "\n"
                ":::"))
            "\n"
            (MdBulletListItem
              "-"
              " "
              (MdParagraph
                (MdText
                  "Item"
                  " "
                  "two"
                  "."))))
          "\n"))"#]]
  .assert_eq(&tree);
  assert_eq!(
    diagnostics.len(),
    1,
    "should produce one diagnostic for misindented prefix"
  );
  assert!(
    format!("{:?}", diagnostics[0].kind).contains("MissingExpectedMdPrefix"),
    "diagnostic should be MissingExpectedMdPrefix: {:?}",
    diagnostics[0].kind,
  );
}

// Nested bullet list with blank line separator and 2-space indent (loose list item)
#[test]
fn parse_nested_bullet_list_with_blank_line() {
  let input = "- Parent item.

  - Child one.
  - Child two.
";
  let (ast, diagnostics) = parse(input);
  let tree = render_tree(&ast);
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics: {diagnostics:?}",
  );
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdBulletList
            (MdBulletListItem
              "-"
              " "
              (MdParagraph
                (MdText
                  "Parent"
                  " "
                  "item"
                  "."))
              "\n"
              "\n"
              (MdPrefix
                " "
                " ")
              (MdBulletList
                (MdBulletListItem
                  "-"
                  " "
                  (MdParagraph
                    (MdText
                      "Child"
                      " "
                      "one"
                      ".")))
                "\n"
                (MdPrefix
                  " "
                  " ")
                (MdBulletListItem
                  "-"
                  " "
                  (MdParagraph
                    (MdText
                      "Child"
                      " "
                      "two"
                      "."))))))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Loose bullet list: blank line + indented bullet nests inside parent in blockquote
#[test]
fn parse_loose_bullet_list_nested_in_blockquote() {
  let input = "> - Parent.
>
>   - Child one.
>   - Child two.
";
  let (ast, diagnostics) = parse(input);
  let tree = render_tree(&ast);
  assert!(diagnostics.is_empty(), "no diagnostics: {diagnostics:?}");
  // blank line in blockquote should nest child list inside parent item
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdBlockquote
            ">"
            " "
            (MdBulletList
              (MdBulletListItem
                "-"
                " "
                (MdParagraph
                  (MdText
                    "Parent"
                    "."))
                "\n"
                (MdPrefix
                  ">")
                "\n"
                (MdPrefix
                  ">"
                  " "
                  " "
                  " ")
                (MdBulletList
                  (MdBulletListItem
                    "-"
                    " "
                    (MdParagraph
                      (MdText
                        "Child"
                        " "
                        "one"
                        ".")))
                  "\n"
                  (MdPrefix
                    ">"
                    " "
                    " "
                    " ")
                  (MdBulletListItem
                    "-"
                    " "
                    (MdParagraph
                      (MdText
                        "Child"
                        " "
                        "two"
                        ".")))))))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Loose ordered list: blank line + indented ordered item nests inside parent in blockquote
#[test]
fn parse_loose_ordered_list_nested_in_blockquote() {
  let input = "> 1. Parent.
>
>    1. Child.
>    2. Child.
";
  let (ast, diagnostics) = parse(input);
  let tree = render_tree(&ast);
  assert!(diagnostics.is_empty(), "no diagnostics: {diagnostics:?}");
  // blank line in blockquote should nest child ordered list inside parent item
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdBlockquote
            ">"
            " "
            (MdOrderedList
              (MdOrderedListItem
                "1"
                "."
                " "
                (MdParagraph
                  (MdText
                    "Parent"
                    "."))
                "\n"
                (MdPrefix
                  ">")
                "\n"
                (MdPrefix
                  ">"
                  " "
                  " "
                  " "
                  " ")
                (MdOrderedList
                  (MdOrderedListItem
                    "1"
                    "."
                    " "
                    (MdParagraph
                      (MdText
                        "Child"
                        ".")))
                  "\n"
                  (MdPrefix
                    ">"
                    " "
                    " "
                    " "
                    " ")
                  (MdOrderedListItem
                    "2"
                    "."
                    " "
                    (MdParagraph
                      (MdText
                        "Child"
                        ".")))))))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Loose bullet list nested inside a container
#[test]
fn parse_loose_bullet_list_nested_in_container() {
  let input = "::: note
- Parent.

  - Child.
:::
";
  let (ast, diagnostics) = parse(input);
  let tree = render_tree(&ast);
  assert!(diagnostics.is_empty(), "no diagnostics: {diagnostics:?}");
  // blank line in container should nest child list inside parent item
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdContainerBlock
            ":::"
            " "
            "note"
            "\n"
            (MdContainerSlot
              (MdBulletList
                (MdBulletListItem
                  "-"
                  " "
                  (MdParagraph
                    (MdText
                      "Parent"
                      "."))
                  "\n"
                  "\n"
                  (MdPrefix
                    " "
                    " ")
                  (MdBulletList
                    (MdBulletListItem
                      "-"
                      " "
                      (MdParagraph
                        (MdText
                          "Child"
                          ".")))))))
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
}

// Loose ordered list nested inside a container
#[test]
fn parse_loose_ordered_list_nested_in_container() {
  let input = "::: note
1. Parent.

   1. Child.
:::
";
  let (ast, diagnostics) = parse(input);
  let tree = render_tree(&ast);
  assert!(diagnostics.is_empty(), "no diagnostics: {diagnostics:?}");
  // blank line in container should nest child ordered list inside parent item
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdContainerBlock
            ":::"
            " "
            "note"
            "\n"
            (MdContainerSlot
              (MdOrderedList
                (MdOrderedListItem
                  "1"
                  "."
                  " "
                  (MdParagraph
                    (MdText
                      "Parent"
                      "."))
                  "\n"
                  "\n"
                  (MdPrefix
                    " "
                    " "
                    " ")
                  (MdOrderedList
                    (MdOrderedListItem
                      "1"
                      "."
                      " "
                      (MdParagraph
                        (MdText
                          "Child"
                          ".")))))))
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
}

// Container block nested inside a blockquote
#[test]
fn parse_container_nested_in_blockquote() {
  let input = r#"> ::: info
>  content here
> :::
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdBlockquote
            ">"
            " "
            (MdContainerBlock
              ":::"
              " "
              "info"
              "\n"
              (MdContainerSlot
                (MdPrefix
                  ">"
                  " ")
                (MdParagraph
                  (MdText
                    " "
                    "content"
                    " "
                    "here")))
              "\n"
              (MdPrefix
                ">"
                " ")
              ":::"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Container with slots nested inside a bullet list item
#[test]
fn parse_container_with_slots_nested_in_bullet_list() {
  let input = "- item
  ::: card
  front content
  === back
  back content
  :::
";
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdBulletList
            (MdBulletListItem
              "-"
              " "
              (MdParagraph
                (MdText
                  "item"))
              "\n"
              (MdPrefix
                " "
                " ")
              (MdContainerBlock
                ":::"
                " "
                "card"
                "\n"
                (MdContainerSlot
                  (MdPrefix
                    " "
                    " ")
                  (MdParagraph
                    (MdText
                      "front"
                      " "
                      "content")))
                "\n"
                (MdPrefix
                  " "
                  " ")
                (MdContainerSlotSeparator
                  "==="
                  " "
                  "back"
                  "\n")
                (MdContainerSlot
                  (MdPrefix
                    " "
                    " ")
                  (MdParagraph
                    (MdText
                      "back"
                      " "
                      "content")))
                "\n"
                (MdPrefix
                  " "
                  " ")
                ":::")))
          "\n"))"#]]
  .assert_eq(&tree);
}
