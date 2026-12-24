use strum::{EnumIter, FromRepr};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash, EnumIter, FromRepr)]
#[repr(u16)]
pub enum SyntaxKind {
  // Top-level
  SourceFile = 0, // root: frontmatter + body

  // Frontmatter (YAML mode) nodes
  YamlFrontmatter = 100,
  YamlMapping,           // block mapping (indentation-based)
  YamlMappingEntry,      // one key: value pair in block mapping
  YamlMappingEntryKey,   // key in a block mapping entry
  YamlMappingEntryValue, // value in a block mapping entry
  YamlSequence,
  YamlSequenceItem, // one - item

  // Body (Markdown mode) nodes
  MdBody = 200,
  MdHeading,
  MdHorizontalRule,
  MdParagraph,
  MdBlockquote,
  MdTable,
  MdTableHeaderRow,
  MdTableDataRow,
  MdTableSeparatorRow,
  MdTableCell,
  MdBulletList,
  MdBulletListItem,
  MdTaskListItem, // `- [ ] ...` or `- [x] ...`
  MdCheckbox,     // `[ ]` or `[x]`
  MdOrderedList,
  MdOrderedListItem,
  MdContainerBlock,     // ::: label ... :::
  MdContainerShorthand, // [[[label {props}]]]
  MdContainerPropBlock, // {key=value}
  MdContainerPropItem,  // key=value or key
  MdContainerSlot,
  MdContainerSlotSeparator,  // ===
  MdLink,                    // [text](url)
  MdReferenceLink,           // [text][label] or [label][]
  MdLinkReferenceDefinition, // [label]: url "title"
  MdLinkLabel,               // label in [text][label] or [label]: url
  MdMedia,                   // ![alt](src)
  MdWikiLink,                // [[Note]], [[Note|Display]], [[Note#Heading]], [[Note#^blockid]]
  MdWikiLinkTarget,          // the "Note#Heading" or "#^blockid" target inside a wiki link
  MdWikiLinkDisplay,         // the display text after | in [[Note|Display]]
  MdFootnoteRef,             // [^label] inline reference
  MdFootnoteDefinition,      // [^label]: definition text
  MdBlockId,                 // ^blockid trailing anchor at end of a block's last line
  MdBold,                    // **text**
  MdItalic,                  // *text* or _text_
  MdBoldItalic,              // ***text***
  MdStrikethrough,           // ~~text~~
  MdHighlight,               // ==text==
  MdComment,                 // %%text%%
  MdText,                    // plain text run
  MdBlankLine,               // blank line separator (a consumed newline between blocks)
  MdPrefix, // prefix tokens on continuation lines (e.g. `>` in blockquotes, indent in lists)

  // Expression nodes
  PrimaryExpr = 300, // An operand in an expression
  ParenExpr,         // (expr)
  CallExpr,          // func(args)
  IndexExpr,         // expr[expr, ...]
  PrefixExpr,
  PostfixExpr,
  BinaryExpr,
  ClosureExpr,   // -> body or (params) -> body
  ParamListExpr, // (a, b) or ()

  // Literals
  // All literals must be wrapped in a primary expr to be treated as an expression
  ListLit,                // Flow sequence in yaml frontmatter & formula mode
  ListItem,               // An item inside a ListLit
  DictLit,                // Flow mapping `{key: value, ...}` in yaml frontmatter & formula mode
  DictEntry,              // one key: value pair in a dict
  DictEntryKey,           // key in a dict entry
  DictEntryValue,         // value in a dict entry
  YamlLiteralBlockStrLit, // | block scalar (preserves newlines)
  YamlFoldedBlockStrLit,  // > block scalar (folds newlines to spaces)
  StringLit,              // String literal + interpolation + math
  InterpFragment,         // Interpolation fragment: ${...}
  MathLit,                // Inline + block math expression
  CodeLit,                // Inline + block code expression
  NumberLit,
  IdentLit,

  // Shared tokens
  Ident = 400,
  Number,
  DqStrStart,   // opening "
  DqStrContent, // text between " and " or ${
  DqStrEnd,     // closing "
  SqStrStart,   // opening '
  SqStrContent, // text between ' and ' or ${
  SqStrEnd,     // closing '
  InterpStart,  // ${
  InterpEnd,    // } closing an interpolation
  Colon,        // :
  Comma,        // ,
  LParen,       // (
  RParen,       // )
  LBracket,     // [
  RBracket,     // ]
  LBrace,       // {
  RBrace,       // }

  InlineMath, // matched $ delimiters, content on same line
  MathBlock,  // matched $ delimiters, content between newlines
  InlineCode, // matched ` delimiters, content on same line
  CodeBlock,  // matched ` delimiters, optional language tag, content between newlines

  // YAML mode tokens
  YamlOp,      // operators: +, -, ., ->, ==, !string, etc.
  YamlComment, // # ...
  YamlIndent,

  // Markdown mode tokens
  MdSymbol,     // a single special char (#, *, ~, -, :, ., etc.)
  MdNumber,     // integer only (for ordered list markers like `1.`, `23.`)
  MdHtmlEntity, // &name; or &#digits; or &#xhex; (e.g. &amp;, &#42;, &#x2A;)
  MdEmoji,      // :name: emoji shortcode (e.g. :rocket:, :heart:)

  // Trivia
  Whitespace = 600,
  Newline,
  Eof,

  // Error
  Error,
}

impl SyntaxKind {
  /// Whether this token is trivia (whitespace, newline, indent, comment)
  pub fn is_trivia(self) -> bool {
    matches!(
      self,
      SyntaxKind::Whitespace
        | SyntaxKind::Newline
        | SyntaxKind::YamlIndent
        | SyntaxKind::YamlComment
    )
  }

  pub fn is_md_block(self) -> bool {
    matches!(
      self,
      SyntaxKind::MdParagraph
        | SyntaxKind::MdHeading
        | SyntaxKind::MdBlockquote
        | SyntaxKind::MdBulletList
        | SyntaxKind::MdOrderedList
        | SyntaxKind::MdTable
        | SyntaxKind::MdContainerBlock
        | SyntaxKind::MdContainerShorthand
        | SyntaxKind::CodeBlock
        | SyntaxKind::MathBlock
        | SyntaxKind::MdHorizontalRule
        | SyntaxKind::MdMedia
        | SyntaxKind::MdFootnoteDefinition
    )
  }

  pub fn is_md_inline(self) -> bool {
    matches!(
      self,
      SyntaxKind::MdBold
        | SyntaxKind::MdItalic
        | SyntaxKind::MdBoldItalic
        | SyntaxKind::MdStrikethrough
        | SyntaxKind::MdHighlight
        | SyntaxKind::MdComment
        | SyntaxKind::MdLink
        | SyntaxKind::MdReferenceLink
        | SyntaxKind::MdWikiLink
        | SyntaxKind::MdFootnoteRef
        | SyntaxKind::MdBlockId
        | SyntaxKind::MdText
        | SyntaxKind::MdHtmlEntity
        | SyntaxKind::MdEmoji
        | SyntaxKind::InlineCode
        | SyntaxKind::InlineMath
        | SyntaxKind::CodeLit
        | SyntaxKind::MathLit
    )
  }
}
