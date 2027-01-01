//! Layer 3: Typed AST nodes wrapping untyped RedNodes
//! Each AST type checks the SyntaxKind on cast, providing a type-safe API over the generic tree structure

use std::collections::BTreeMap;
use std::hash::Hash;

use crate::syntax::syntax_kind::SyntaxKind;
use typedown_macros::{AstNode, wrapper_ast_node};
use typedown_types::either::Either;
use typedown_types::istr::IStr;
use typedown_types::unescape::{unescape, unescape_html_entity};

use crate::syntax::red::RedNode;

/// All AST nodes implement this trait
pub trait AstNode: Sized + Clone + Eq + Hash + Send + Sync {
  /// Try to cast a RedNode into this AST type
  /// Returns None if the SyntaxKind doesn't match
  fn cast(syntax: RedNode) -> Option<Self>;

  /// Try to cast a RedNode into this AST type
  /// Returns the owned node back on failure
  fn cast_or_recover(syntax: RedNode) -> Either<Self, RedNode> {
    match Self::cast(syntax.clone()) {
      Some(node) => Either::Left(node),
      None => Either::Right(syntax),
    }
  }

  /// Access the underlying RedNode
  fn syntax(&self) -> &RedNode;
}

fn child<T: AstNode>(parent: &RedNode) -> Option<T> {
  parent.children().find_map(T::cast)
}

fn children<T: AstNode>(parent: &RedNode) -> impl Iterator<Item = T> {
  parent.children().filter_map(T::cast)
}

/* Top-level nodes */

/// The root of a Typedown file: frontmatter + body
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct SourceFile(RedNode);

impl SourceFile {
  /// Whether the file has a non-empty frontmatter section (opened with ---)
  pub fn has_nonempty_frontmatter(&self) -> bool {
    self
      .frontmatter()
      .is_some_and(|frontmatter| !frontmatter.syntax().green_children().is_empty())
  }

  /// Return the frontmatter of the source file
  pub fn frontmatter(&self) -> Option<YamlFrontmatter> {
    child::<YamlFrontmatter>(&self.0)
  }

  /// Return the body of the source file
  pub fn body(&self) -> Option<MdBody> {
    child::<MdBody>(&self.0)
  }
}

/// The YAML frontmatter
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct YamlFrontmatter(RedNode);

impl YamlFrontmatter {
  /// Return the top-level mapping in the frontmatter
  pub fn mapping(&self) -> Option<YamlMapping> {
    child::<YamlMapping>(&self.0)
  }
}

/// The YAML mapping
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct YamlMapping(RedNode);

impl YamlMapping {
  /// Return an iterator over the mapping keys
  pub fn keys(&self) -> impl Iterator<Item = IStr> {
    children::<YamlMappingEntry>(&self.0).filter_map(|entry| entry.key())
  }

  /// Return an iterator over the mapping values
  pub fn values(&self) -> impl Iterator<Item = Expr> {
    children::<YamlMappingEntry>(&self.0).filter_map(|entry| entry.value())
  }

  /// Return an iterator over the entries
  pub fn entries(&self) -> impl Iterator<Item = (IStr, Expr)> {
    children::<YamlMappingEntry>(&self.0).filter_map(|entry| entry.entry())
  }

  /// Find a mapping entry by key name
  pub fn find_entry(&self, target: &str) -> Option<YamlMappingEntry> {
    children::<YamlMappingEntry>(&self.0)
      .find(|entry| entry.key().is_some_and(|key| key.as_str() == target))
  }
}

/// The YAML mapping's key-value pair
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct YamlMappingEntry(RedNode);

impl YamlMappingEntry {
  /// Return the key of this mapping entry
  pub fn key(&self) -> Option<IStr> {
    let key_node = self.key_node()?;
    key_node.green_children().iter().find_map(|child| {
      let token = child.as_token()?;
      (token.kind() == SyntaxKind::Ident)
        .then(|| token.text())
        .flatten()
    })
  }

  /// Return the key CST node of this mapping entry
  pub fn key_node(&self) -> Option<RedNode> {
    self
      .0
      .children()
      .find(|child| child.kind() == SyntaxKind::YamlMappingEntryKey)
  }

  /// Return the value of this mapping entry
  pub fn value(&self) -> Option<Expr> {
    let entry_value = self
      .0
      .children()
      .find(|child| child.kind() == SyntaxKind::YamlMappingEntryValue)?;
    entry_value.children().find_map(Expr::cast)
  }

  /// Return the entry of this mapping entry
  pub fn entry(&self) -> Option<(IStr, Expr)> {
    Some((self.key()?, self.value()?))
  }

  pub fn is_inside_schema_properties(&self) -> bool {
    let descriptor_mapping = match self.0.parent() {
      Some(parent) if parent.kind() == SyntaxKind::YamlMapping => parent,
      _ => return false,
    };
    let prop_entry_value = match descriptor_mapping.parent() {
      Some(parent) if parent.kind() == SyntaxKind::YamlMappingEntryValue => parent,
      _ => return false,
    };
    let prop_entry = match prop_entry_value.parent() {
      Some(parent) if parent.kind() == SyntaxKind::YamlMappingEntry => parent,
      _ => return false,
    };
    let properties_mapping = match prop_entry.parent() {
      Some(parent) if parent.kind() == SyntaxKind::YamlMapping => parent,
      _ => return false,
    };
    let properties_entry_value = match properties_mapping.parent() {
      Some(parent) if parent.kind() == SyntaxKind::YamlMappingEntryValue => parent,
      _ => return false,
    };
    let properties_entry = match properties_entry_value.parent() {
      Some(parent) if parent.kind() == SyntaxKind::YamlMappingEntry => parent,
      _ => return false,
    };
    YamlMappingEntry::cast(properties_entry)
      .and_then(|entry| entry.key())
      .is_some_and(|key| key == IStr::constant_properties())
  }
}

/// The YAML sequence
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct YamlSequence(RedNode);
impl YamlSequence {
  /// Return the items of this sequence
  pub fn values(&self) -> impl Iterator<Item = Expr> {
    children::<YamlSequenceItem>(&self.0).filter_map(|expr| expr.value())
  }
}

/// The YAML sequence item
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct YamlSequenceItem(RedNode);

impl YamlSequenceItem {
  /// Return the value of this sequence item
  pub fn value(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }
}

/// The Markdown body
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdBody(RedNode);

impl MdBody {
  pub fn block_elements(&self) -> impl Iterator<Item = MdBlockElement> {
    children::<MdBlockElement>(&self.0)
  }
}

#[wrapper_ast_node(SyntaxKind = [
  MdHeading, MdParagraph, MdBlockquote, MdTable,
  MdBulletList, MdOrderedList, MdContainerBlock, MdContainerShorthand,
  MdLink, MdMedia,
  MdBold, MdItalic, MdBoldItalic, MdStrikethrough, MdHighlight, MdComment,
  MdFootnoteRef, MdText, MdHtmlEntity,
])]
pub enum MdNode {}

#[wrapper_ast_node(SyntaxKind = [
  MdHeading, MdParagraph, MdBlockquote, MdTable,
  MdBulletList, MdOrderedList, MdContainerBlock, MdContainerShorthand,
  MathBlock, CodeBlock,
  MdMedia, MdHorizontalRule, MdFootnoteDefinition,
])]
pub enum MdBlockElement {}

#[wrapper_ast_node(SyntaxKind = [
  MdLink, MdMedia,
  MdWikiLink, MdFootnoteRef, MdBlockId,
  MdBold, MdItalic, MdBoldItalic, MdStrikethrough, MdHighlight, MdComment,
  MdText, MdHtmlEntity,
  InlineCode, InlineMath,
  CodeLit, MathLit,
  InterpFragment,
])]
pub enum MdInlineElement {}

/// The Markdown heading
/// Represented by: ## Heading
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdHeading(RedNode);

impl MdHeading {
  /// Returns the heading level (1 for `#`, 2 for `##`, etc.)
  pub fn level(&self) -> usize {
    self
      .0
      .children()
      .next()
      .and_then(|child| {
        child.as_token().map(|token| {
          token
            .text_str()
            .unwrap_or("")
            .chars()
            .filter(|ch| *ch == '#')
            .count()
        })
      })
      .unwrap_or(0)
  }

  pub fn inline_elements(&self) -> impl Iterator<Item = MdInlineElement> {
    children::<MdInlineElement>(&self.0)
  }
}

/// The Markdown paragraph
/// Represented by: Paragraph ..
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdParagraph(RedNode);

impl MdParagraph {
  pub fn inline_elements(&self) -> impl Iterator<Item = MdInlineElement> {
    children::<MdInlineElement>(&self.0)
  }

  pub fn block_elements(&self) -> impl Iterator<Item = MdBlockElement> {
    children::<MdBlockElement>(&self.0)
  }
}

/// The Markdown blockquote
/// Represented by: > Blockquote
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdBlockquote(RedNode);

impl MdBlockquote {
  pub fn block_elements(&self) -> impl Iterator<Item = MdBlockElement> {
    children::<MdBlockElement>(&self.0)
  }
}

/// The Markdown table
/// Represented by:
/// | header 1 | header 2 |
/// | -------- | -------- |
/// | data 1   | data 2   |
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdTable(RedNode);

impl MdTable {
  pub fn header(&self) -> Option<MdTableHeaderRow> {
    self.0.children().find_map(MdTableHeaderRow::cast)
  }

  pub fn rows(&self) -> impl Iterator<Item = MdTableDataRow> {
    children::<MdTableDataRow>(&self.0)
  }
}

/// The Markdown data row in a table
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdTableDataRow(RedNode);

impl MdTableDataRow {
  pub fn cells(&self) -> impl Iterator<Item = MdTableCell> {
    children::<MdTableCell>(&self.0)
  }
}

/// The Markdown header row in a table
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdTableHeaderRow(RedNode);

impl MdTableHeaderRow {
  pub fn cells(&self) -> impl Iterator<Item = MdTableCell> {
    children::<MdTableCell>(&self.0)
  }
}

/// The Markdown cell in a table
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdTableCell(RedNode);

impl MdTableCell {
  pub fn inline_elements(&self) -> impl Iterator<Item = MdInlineElement> {
    children::<MdInlineElement>(&self.0)
  }
}

/// The Markdown bullet list
/// Represented by:
/// - item 1
/// - item 2
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdBulletList(RedNode);

impl MdBulletList {
  pub fn items(&self) -> impl Iterator<Item = MdBulletListItem> {
    children::<MdBulletListItem>(&self.0)
  }
}

/// The Markdown bullet list item
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdBulletListItem(RedNode);

impl MdBulletListItem {
  pub fn block_elements(&self) -> impl Iterator<Item = MdBlockElement> {
    children::<MdBlockElement>(&self.0)
  }
}

/// A task list item: `- [ ] ...` or `- [x] ...`
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdTaskListItem(RedNode);

impl MdTaskListItem {
  pub fn checkbox(&self) -> Option<MdCheckbox> {
    child::<MdCheckbox>(&self.0)
  }

  pub fn block_elements(&self) -> impl Iterator<Item = MdBlockElement> {
    children::<MdBlockElement>(&self.0)
  }
}

/// A checkbox marker inside a task list item: `[ ]` or `[x]`
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdCheckbox(RedNode);

impl MdCheckbox {
  pub fn is_checked(&self) -> bool {
    self.0.green_children().iter().any(|child| {
      if let Some(token) = child.as_token() {
        token
          .text_str()
          .is_some_and(|text| text.eq_ignore_ascii_case("x"))
      } else {
        false
      }
    })
  }
}

/// The Markdown ordered list
/// Represented by:
/// 1. item 1
/// 2. item 2
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdOrderedList(RedNode);

impl MdOrderedList {
  pub fn items(&self) -> impl Iterator<Item = MdOrderedListItem> {
    children::<MdOrderedListItem>(&self.0)
  }
}

/// The Markdown ordered list item
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdOrderedListItem(RedNode);

impl MdOrderedListItem {
  pub fn block_elements(&self) -> impl Iterator<Item = MdBlockElement> {
    children::<MdBlockElement>(&self.0)
  }

  /// Returns the numeric index of this list item (e.g. 1, 2, 3)
  pub fn index(&self) -> Option<usize> {
    self.0.children().next().and_then(|child| {
      child
        .as_token()
        .and_then(|token| token.text_str().and_then(|text| text.parse().ok()))
    })
  }
}

/// The Markdown container block
/// Represented by:
/// ::: label
///  content
/// :::
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdContainerBlock(RedNode);

impl MdContainerBlock {
  /// Collect the kebab-case label (e.g. directory-index)
  pub fn label(&self) -> Option<IStr> {
    let mut label = String::new();

    for child in self.0.children() {
      match child.kind() {
        SyntaxKind::Ident => label.push_str(child.text().as_str()),
        SyntaxKind::MdSymbol if child.text() == IStr::constant_dash() && !label.is_empty() => {
          label.push('-')
        }
        _ => {
          if !label.is_empty() {
            break;
          }
        }
      }
    }

    if label.is_empty() {
      None
    } else {
      Some(IStr::new(&label))
    }
  }

  // Title text after the label on the opening line
  pub fn title(&self) -> Option<String> {
    let mut found_label = false;
    let mut title_parts = Vec::new();

    for child in self.0.children() {
      // Skip until we find the label identifier
      if !found_label {
        if child.kind() == SyntaxKind::Ident {
          found_label = true;
        }
        continue;
      }
      // Stop at the first newline after the label
      if child.kind() == SyntaxKind::Newline {
        break;
      }
      // Collect text tokens as part of the title
      if let Some(token) = child.as_token()
        && let Some(text) = token.text()
      {
        title_parts.push(text.to_string());
      }
    }

    let title = title_parts.join("").trim().to_string();

    if title.is_empty() { None } else { Some(title) }
  }

  pub fn props(&self) -> Vec<(String, Option<String>)> {
    extract_props_from_container(&self.0)
  }

  pub fn prop_names(&self) -> Vec<String> {
    self.props().into_iter().map(|(key, _)| key).collect()
  }

  pub fn prop_values(&self) -> BTreeMap<String, String> {
    self
      .props()
      .into_iter()
      .filter_map(|(key, value)| Some((key, value?)))
      .collect()
  }

  pub fn slot_names(&self) -> Vec<String> {
    self
      .0
      .children()
      .filter(|child| child.kind() == SyntaxKind::MdContainerSlotSeparator)
      .filter_map(|separator| {
        let text = separator.text();
        let rest = text.as_str().trim().strip_prefix("===")?;
        let name = rest.trim();
        if name.is_empty() {
          None
        } else {
          Some(name.to_string())
        }
      })
      .collect()
  }

  pub fn value(&self) -> impl Iterator<Item = MdNode> {
    self.0.children().filter_map(MdNode::cast)
  }
}

/// Self-closing container shorthand
/// Represented by: [[[label {props}]]]
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdContainerShorthand(RedNode);

impl MdContainerShorthand {
  /// Collect the kebab-case label (e.g. directory-index)
  pub fn label(&self) -> Option<IStr> {
    let mut label = String::new();

    for child in self.0.children() {
      match child.kind() {
        SyntaxKind::Ident => label.push_str(child.text().as_str()),
        SyntaxKind::MdSymbol if child.text() == IStr::constant_dash() && !label.is_empty() => {
          label.push('-')
        }
        _ => {
          if !label.is_empty() {
            break;
          }
        }
      }
    }

    if label.is_empty() {
      None
    } else {
      Some(IStr::new(&label))
    }
  }

  pub fn props(&self) -> Vec<(String, Option<String>)> {
    extract_props_from_container(&self.0)
  }

  pub fn prop_names(&self) -> Vec<String> {
    self.props().into_iter().map(|(key, _)| key).collect()
  }

  pub fn prop_values(&self) -> BTreeMap<String, String> {
    self
      .props()
      .into_iter()
      .filter_map(|(key, value)| Some((key, value?)))
      .collect()
  }
}

// Extract (key, optional value) pairs from a container's prop block
fn extract_props_from_container(container: &RedNode) -> Vec<(String, Option<String>)> {
  let Some(prop_block) = container
    .children()
    .find(|child| child.kind() == SyntaxKind::MdContainerPropBlock)
  else {
    return Vec::new();
  };

  prop_block
    .children()
    .filter(|item| item.kind() == SyntaxKind::MdContainerPropItem)
    .filter_map(|item| {
      let text = item.text();
      let trimmed = text.as_str().trim();
      if let Some(eq) = trimmed.find('=') {
        let key = trimmed[..eq].to_string();
        let raw_value = &trimmed[eq + 1..];
        let value = raw_value
          .trim_matches(|char| char == '"' || char == '\'')
          .to_string();
        Some((key, Some(value)))
      } else if !trimmed.is_empty() {
        Some((trimmed.to_string(), None))
      } else {
        None
      }
    })
    .collect()
}

/// The Markdown link
/// Represented by: [alt](link)
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdLink(RedNode);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MdReferenceLink(RedNode);

impl AstNode for MdReferenceLink {
  fn cast(syntax: RedNode) -> Option<Self> {
    (syntax.kind() == SyntaxKind::MdReferenceLink).then_some(Self(syntax))
  }
  fn syntax(&self) -> &RedNode {
    &self.0
  }
}

impl MdReferenceLink {
  /// Normalized (lowercased, trimmed) reference label, falling back to link text for `[label][]`.
  pub fn label(&self) -> IStr {
    let mut label = String::new();
    let mut link_text = String::new();
    let mut seen_rbracket = false;
    for child in self.0.children() {
      if child.kind() == SyntaxKind::MdLinkLabel {
        label = child.text().as_str().trim().to_lowercase();
      } else if child.kind() == SyntaxKind::RBracket && !seen_rbracket {
        seen_rbracket = true;
      } else if !seen_rbracket && child.kind() != SyntaxKind::LBracket {
        link_text.push_str(child.text().as_str());
      }
    }
    if label.is_empty() {
      IStr::new(&link_text.trim().to_lowercase())
    } else {
      IStr::new(&label)
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MdLinkReferenceDefinition(RedNode);

impl AstNode for MdLinkReferenceDefinition {
  fn cast(syntax: RedNode) -> Option<Self> {
    (syntax.kind() == SyntaxKind::MdLinkReferenceDefinition).then_some(Self(syntax))
  }
  fn syntax(&self) -> &RedNode {
    &self.0
  }
}

impl MdLinkReferenceDefinition {
  pub fn label_node(&self) -> Option<RedNode> {
    self
      .0
      .children()
      .find(|child| child.kind() == SyntaxKind::MdLinkLabel)
  }

  /// Normalized (lowercased, trimmed) reference label
  pub fn label(&self) -> Option<IStr> {
    let label = self.label_node()?.text().as_str().trim().to_lowercase();
    (!label.is_empty()).then(|| IStr::new(&label))
  }

  /// URL and optional unquoted title.
  pub fn url_and_title(&self) -> Option<(String, Option<String>)> {
    let mut text_nodes = self
      .0
      .children()
      .filter(|child| child.kind() == SyntaxKind::MdText)
      .map(|child| child.text().to_string());
    let url = text_nodes.next()?.trim().to_string();
    if url.is_empty() {
      return None;
    }
    let title = text_nodes
      .next()
      .map(|raw| raw.trim().to_string())
      .filter(|trimmed| !trimmed.is_empty())
      .map(|trimmed| {
        trimmed
          .strip_prefix('"')
          .and_then(|inner| inner.strip_suffix('"'))
          .or_else(|| {
            trimmed
              .strip_prefix('\'')
              .and_then(|inner| inner.strip_suffix('\''))
          })
          .unwrap_or(&trimmed)
          .to_string()
      });
    Some((url, title))
  }
}

impl MdLink {
  pub fn alt(&self) -> Option<MdText> {
    self.0.children().find_map(MdText::cast)
  }

  // URL is the MdText after the `(` delimiter
  // For normal links: [alt](url) -> second MdText
  // For linked images: [![alt](img)](url) -> first (and only) MdText
  // If a title is present, the raw text is `url "title"` - we strip the title part
  pub fn url(&self) -> Option<MdText> {
    let mut found_lparen = false;

    for child in self.0.children() {
      if child.kind() == SyntaxKind::LParen {
        found_lparen = true;
      } else if found_lparen && let Some(text) = MdText::cast(child) {
        return Some(text);
      }
    }
    None
  }

  /// Extract the title from `[text](url "title")`
  /// The title is the third MdText child (after alt and url)
  pub fn title(&self) -> Option<MdText> {
    let mut found_lparen = false;
    let mut found_url = false;

    for child in self.0.children() {
      if child.kind() == SyntaxKind::LParen {
        found_lparen = true;
      } else if found_lparen && let Some(text) = MdText::cast(child) {
        if found_url {
          return Some(text);
        }
        found_url = true;
      }
    }
    None
  }
}

/// A horizontal rule
/// Represented by: ---
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdHorizontalRule(RedNode);

/// The Markdown media
/// Represented by: ![alt](link)
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdMedia(RedNode);

impl MdMedia {
  pub fn alt(&self) -> Option<MdText> {
    self.0.children().find_map(MdText::cast)
  }

  pub fn url(&self) -> Option<MdText> {
    self.0.children().filter_map(MdText::cast).nth(1)
  }

  /// Extract the title/caption from `![alt](url "title")`
  /// The title is the third MdText child (after alt and url)
  pub fn title(&self) -> Option<MdText> {
    self.0.children().filter_map(MdText::cast).nth(2)
  }
}

/// A wiki link: [[Note]], [[Note|Display]], [[Note#Heading]], [[Note#^blockid]], [[#Heading]]
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdWikiLink(RedNode);

impl MdWikiLink {
  /// The note name part (before `#`), or empty string for same-file links like `[[#Heading]]`.
  pub fn resource_name(&self) -> IStr {
    let mut result = String::new();
    for child in self.0.children() {
      if child.kind() == SyntaxKind::MdWikiLinkTarget {
        // Target is everything before the first `#`
        for token in child.children() {
          if token.as_token().is_some_and(|tok| {
            tok.kind() == SyntaxKind::MdSymbol && tok.text() == Some(IStr::constant_hash())
          }) {
            break;
          }
          result.push_str(token.text().as_str());
        }
        break;
      }
    }
    IStr::new(result.trim())
  }

  /// The fragment part (after `#`, before `|`), without the leading `#`.
  /// Returns `None` if there is no `#` in the target.
  pub fn fragment(&self) -> Option<String> {
    let target = self
      .0
      .children()
      .find(|child| child.kind() == SyntaxKind::MdWikiLinkTarget)?;
    let mut past_hash = false;
    let mut result = String::new();
    for token in target.children() {
      if !past_hash {
        if token.as_token().is_some_and(|tok| {
          tok.kind() == SyntaxKind::MdSymbol && tok.text() == Some(IStr::constant_hash())
        }) {
          past_hash = true;
        }
      } else {
        result.push_str(token.text().as_str());
      }
    }
    past_hash.then(|| result.trim().to_string())
  }

  /// The parsed fragment, distinguishing headings from block IDs
  /// Returns `None` if there is no `#` or if the fragment is empty (e.g. `[[Note#]]`)
  pub fn parsed_fragment(&self) -> Option<WikiLinkFragment> {
    let raw = self.fragment()?;
    if raw.is_empty() {
      return None;
    }
    if raw.starts_with('^') {
      Some(WikiLinkFragment::BlockId(
        raw.trim_start_matches('^').to_string(),
      ))
    } else {
      Some(WikiLinkFragment::Heading(raw))
    }
  }

  /// The display text (after `|`). Falls back to default display if no `|` given.
  pub fn display_text(&self) -> Option<String> {
    let display = self
      .0
      .children()
      .find(|child| child.kind() == SyntaxKind::MdWikiLinkDisplay)?;
    Some(display.text().as_str().trim().to_string())
  }

  /// The `MdWikiLinkTarget` child node (contains note name and optional fragment).
  pub fn target_node(&self) -> Option<RedNode> {
    self
      .0
      .children()
      .find(|child| child.kind() == SyntaxKind::MdWikiLinkTarget)
  }

  /// The range (start_offset, end_offset) of just the note name portion of the target.
  /// Returns `None` for same-file links like `[[#Heading]]`.
  pub fn resource_name_range(&self) -> Option<(usize, usize)> {
    let target = self.target_node()?;
    let mut end = None;
    for token in target.children() {
      if token.as_token().is_some_and(|tok| {
        tok.kind() == SyntaxKind::MdSymbol && tok.text() == Some(IStr::constant_hash())
      }) {
        end = Some(token.start_offset());
        break;
      }
    }
    let resource_name = self.resource_name();
    if resource_name.is_empty() {
      return None;
    }
    let start = target.start_offset();
    let end = end.unwrap_or_else(|| target.start_offset() + target.text_len());
    Some((start, end))
  }

  /// The range (start_offset, end_offset) of just the fragment portion (after `#`, excluding `#`).
  pub fn fragment_range(&self) -> Option<(usize, usize)> {
    let target = self.target_node()?;
    let mut hash_end = None;
    for token in target.children() {
      if token.as_token().is_some_and(|tok| {
        tok.kind() == SyntaxKind::MdSymbol && tok.text() == Some(IStr::constant_hash())
      }) {
        hash_end = Some(token.start_offset() + 1);
        break;
      }
    }
    let hash_end = hash_end?;
    let target_end = target.start_offset() + target.text_len();
    if hash_end >= target_end {
      return None;
    }
    Some((hash_end, target_end))
  }
}

/// The typed fragment of a wiki link target, after the `#` separator
#[derive(Clone, Debug, PartialEq)]
pub enum WikiLinkFragment {
  /// A heading reference: `[[Note#My Heading]]`
  Heading(String),
  /// A block ID reference: `[[Note#^blockid]]` - stores the ID without the `^`
  BlockId(String),
}

/// A block ID definition: `^blockid` at the end of a block's last line
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdBlockId(RedNode);

impl MdBlockId {
  /// The block ID string without the leading `^`
  pub fn id(&self) -> IStr {
    let raw = self.0.text();
    IStr::new(raw.as_str().trim().trim_start_matches('^'))
  }

  /// The byte range (start, end) of just the ID part, excluding the leading `^`
  pub fn id_range(&self) -> (usize, usize) {
    let start = self.0.start_offset();
    let end = start + self.0.text_len();
    // skip leading whitespace and `^`
    let raw = self.0.text();
    let raw_str = raw.as_str();
    let prefix_len = raw_str.len()
      - raw_str
        .trim_start_matches(|ch: char| ch.is_whitespace() || ch == '^')
        .len();
    (start + prefix_len, end)
  }
}

/// The Markdown bold text
/// Represented by: **bold**
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdBold(RedNode);

impl MdBold {
  pub fn inline_elements(&self) -> impl Iterator<Item = MdInlineElement> {
    children::<MdInlineElement>(&self.0)
  }
}

/// The Markdown italic text
/// Represented by: _italic_ or *italic*
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdItalic(RedNode);

impl MdItalic {
  pub fn inline_elements(&self) -> impl Iterator<Item = MdInlineElement> {
    children::<MdInlineElement>(&self.0)
  }
}

/// The Markdown bolditalic text
/// Represented by: ***italic***
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdBoldItalic(RedNode);

impl MdBoldItalic {
  pub fn inline_elements(&self) -> impl Iterator<Item = MdInlineElement> {
    children::<MdInlineElement>(&self.0)
  }
}

/// The Markdown strikethrough text
/// Represented by: ~strikethrough~
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdStrikethrough(RedNode);

impl MdStrikethrough {
  pub fn inline_elements(&self) -> impl Iterator<Item = MdInlineElement> {
    children::<MdInlineElement>(&self.0)
  }
}

/// Represented by: [^label]
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdFootnoteRef(RedNode);

impl MdFootnoteRef {
  pub fn label(&self) -> IStr {
    let result: String = self
      .0
      .children()
      .filter(|child| {
        matches!(child.kind(), SyntaxKind::Ident | SyntaxKind::MdNumber)
          || (child.kind() == SyntaxKind::MdSymbol && child.text() == IStr::constant_dash())
      })
      .map(|child| child.text().as_str().to_string())
      .collect::<Vec<_>>()
      .join("");
    IStr::new(&result)
  }
}

/// Represented by: [^label]: definition text
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdFootnoteDefinition(RedNode);

impl MdFootnoteDefinition {
  pub fn label(&self) -> IStr {
    let result: String = self
      .0
      .children()
      .filter(|child| {
        matches!(child.kind(), SyntaxKind::Ident | SyntaxKind::MdNumber)
          || (child.kind() == SyntaxKind::MdSymbol && child.text() == IStr::constant_dash())
      })
      .map(|child| child.text().as_str().to_string())
      .collect::<Vec<_>>()
      .join("");
    IStr::new(&result)
  }

  pub fn inline_elements(&self) -> impl Iterator<Item = MdInlineElement> {
    children::<MdInlineElement>(&self.0)
  }
}

/// Represented by: ==highlight==
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdHighlight(RedNode);

impl MdHighlight {
  pub fn inline_elements(&self) -> impl Iterator<Item = MdInlineElement> {
    children::<MdInlineElement>(&self.0)
  }
}

/// Represented by: %%comment%%
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdComment(RedNode);

impl MdComment {
  pub fn value(&self) -> IStr {
    self.0.text()
  }
}

/// The Markdown plaintext
/// Represented by: text
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdText(RedNode);

impl MdText {
  pub fn value(&self) -> IStr {
    self.0.text()
  }
}

/// An HTML entity in markdown text, e.g. &amp; &#42; &#x2A;
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MdHtmlEntity(RedNode);

impl MdHtmlEntity {
  pub fn decode(&self) -> Option<String> {
    let raw = self.0.as_token()?.text()?.to_string();
    Some(unescape_html_entity(&raw))
  }
}

// Expression nodes
#[wrapper_ast_node(SyntaxKind = [
  NumberLit, StringLit, CodeLit, MathLit, IdentLit,
  ListLit, DictLit,
  ParenExpr, CallExpr, PrefixExpr, PostfixExpr, BinaryExpr, IndexExpr,
  ClosureExpr,
  YamlMapping, YamlSequence,
])]
pub enum Expr {}

pub enum LitValue {
  Number(f64),
  Str(Vec<Either<IStr, InterpFragment>>),
  Code(IStr),
  Math(IStr),
  Ident(IStr),
  List(Vec<ListItem>),
  Dict(Vec<DictEntry>),
}

#[wrapper_ast_node(SyntaxKind = [
  NumberLit, StringLit, CodeLit, MathLit, IdentLit,
  ListLit, DictLit,
])]
pub enum Lit {}

impl Lit {
  pub fn value(&self) -> Option<LitValue> {
    match self {
      Lit::NumberLit(number) => Some(LitValue::Number(number.value()?)),
      Lit::StringLit(string) => Some(LitValue::Str(string.fragments().collect())),
      Lit::CodeLit(code) => Some(LitValue::Code(code.value()?)),
      Lit::MathLit(math) => Some(LitValue::Math(math.value()?)),
      Lit::IdentLit(ident) => Some(LitValue::Ident(ident.value()?)),
      Lit::ListLit(list) => Some(LitValue::List(list.items().collect())),
      Lit::DictLit(dict) => Some(LitValue::Dict(dict.entries().collect())),
    }
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct ParenExpr(RedNode);

impl ParenExpr {
  pub fn expr(&self) -> Option<Expr> {
    self.0.children().find_map(Expr::cast)
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct YamlOp(RedNode);

pub enum YamlOpKind {
  Plus,
  Minus,
  Tilde,
  Not,
  And,
  Or,
  Pipe,
  Eq,
  NotEq,
  Lt,
  Gt,
  LtEq,
  GtEq,
  Mul,
  Div,
  Mod,
  Pow,
  Dot,
  Tag(IStr),
}

impl YamlOpKind {
  pub fn as_str(&self) -> &str {
    match self {
      YamlOpKind::Plus => "+",
      YamlOpKind::Minus => "-",
      YamlOpKind::Tilde => "~",
      YamlOpKind::Not => "!",
      YamlOpKind::And => "&&",
      YamlOpKind::Or => "||",
      YamlOpKind::Pipe => "|",
      YamlOpKind::Eq => "==",
      YamlOpKind::NotEq => "!=",
      YamlOpKind::Lt => "<",
      YamlOpKind::Gt => ">",
      YamlOpKind::LtEq => "<=",
      YamlOpKind::GtEq => ">=",
      YamlOpKind::Mul => "*",
      YamlOpKind::Div => "/",
      YamlOpKind::Mod => "%",
      YamlOpKind::Pow => "**",
      YamlOpKind::Dot => ".",
      YamlOpKind::Tag(tag) => tag.as_str(),
    }
  }
}

impl YamlOp {
  pub fn kind(&self) -> Option<YamlOpKind> {
    let text = self.0.as_token()?.text()?;
    let kind = if text == IStr::constant_plus() {
      YamlOpKind::Plus
    } else if text == IStr::constant_dash() {
      YamlOpKind::Minus
    } else if text == IStr::constant_tilde() {
      YamlOpKind::Tilde
    } else if text == IStr::constant_bang() {
      YamlOpKind::Not
    } else if text == IStr::constant_double_eq() {
      YamlOpKind::Eq
    } else if text == IStr::constant_star() {
      YamlOpKind::Mul
    } else if text == IStr::constant_double_star() {
      YamlOpKind::Pow
    } else if text == IStr::constant_dot() {
      YamlOpKind::Dot
    } else if text == IStr::constant_pipe() {
      YamlOpKind::Pipe
    } else if text == IStr::constant_gt() {
      YamlOpKind::Gt
    } else if text == IStr::constant_double_amp() {
      YamlOpKind::And
    } else if text == IStr::constant_double_pipe() {
      YamlOpKind::Or
    } else if text == IStr::constant_bang_eq() {
      YamlOpKind::NotEq
    } else if text == IStr::constant_lt() {
      YamlOpKind::Lt
    } else if text == IStr::constant_lt_eq() {
      YamlOpKind::LtEq
    } else if text == IStr::constant_gt_eq() {
      YamlOpKind::GtEq
    } else if text == IStr::constant_slash() {
      YamlOpKind::Div
    } else if text == IStr::constant_percent() {
      YamlOpKind::Mod
    } else {
      // Tag: !typename
      {
        let tag = text.as_str().strip_prefix('!')?;
        YamlOpKind::Tag(IStr::new(tag))
      }
    };
    Some(kind)
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct CallExpr(RedNode);

impl CallExpr {
  /// Return the callee expression
  pub fn callee(&self) -> Option<Expr> {
    children::<Expr>(&self.0).next()
  }

  /// Return all argument expressions
  pub fn args(&self) -> Vec<Expr> {
    children::<Expr>(&self.0).skip(1).collect()
  }

  /// Return the nth argument (0-indexed)
  pub fn arg(&self, nth: usize) -> Option<Expr> {
    children::<Expr>(&self.0).skip(1).nth(nth)
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct PrefixExpr(RedNode);

impl PrefixExpr {
  /// Return the operand expression
  pub fn expr(&self) -> Option<Expr> {
    child::<Expr>(&self.0)
  }

  /// Return the operator
  pub fn op(&self) -> Option<YamlOp> {
    self.0.children().find_map(YamlOp::cast)
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct PostfixExpr(RedNode);

impl PostfixExpr {
  /// Return the operand expression
  pub fn expr(&self) -> Option<Expr> {
    child::<Expr>(&self.0)
  }

  /// Return the operator
  pub fn op(&self) -> Option<YamlOp> {
    self.0.children().find_map(YamlOp::cast)
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct BinaryExpr(RedNode);

impl BinaryExpr {
  /// Return the left operand expression
  pub fn left(&self) -> Option<Expr> {
    children::<Expr>(&self.0).next()
  }

  /// Return the operator
  pub fn op(&self) -> Option<YamlOp> {
    self.0.children().find_map(YamlOp::cast)
  }

  /// Return the right operand expression
  pub fn right(&self) -> Option<Expr> {
    children::<Expr>(&self.0).nth(1)
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct IndexExpr(RedNode);

impl IndexExpr {
  /// Return the indexed expression
  pub fn expr(&self) -> Option<Expr> {
    children::<Expr>(&self.0).next()
  }

  /// Return all index argument expressions
  pub fn indices(&self) -> Vec<Expr> {
    children::<Expr>(&self.0).skip(1).collect()
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct ParamListExpr(RedNode);

impl ParamListExpr {
  /// Return all parameter identifier expressions in the parameter list
  pub fn params(&self) -> impl Iterator<Item = IdentLit> {
    children::<IdentLit>(&self.0)
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct ClosureExpr(RedNode);

impl ClosureExpr {
  /// Return the parameters of the closure: either a parameter list `(a, b)` or `()`
  /// or a single bare identifier `x`
  pub fn params(&self) -> Option<Either<ParamListExpr, IdentLit>> {
    if let Some(param_list) = child::<ParamListExpr>(&self.0) {
      Some(Either::Left(param_list))
    } else {
      child::<IdentLit>(&self.0).map(Either::Right)
    }
  }

  /// Return the body expression of the closure
  pub fn body(&self) -> Option<Expr> {
    children::<Expr>(&self.0).last()
  }
}

// Literals
#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct ListLit(RedNode);

impl ListLit {
  pub fn items(&self) -> impl Iterator<Item = ListItem> {
    children::<ListItem>(&self.0)
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct ListItem(RedNode);

impl ListItem {
  pub fn value(&self) -> Option<Expr> {
    child::<Expr>(&self.0)
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct DictLit(RedNode);

impl DictLit {
  pub fn entries(&self) -> impl Iterator<Item = DictEntry> {
    children::<DictEntry>(&self.0)
  }

  pub fn keys(&self) -> impl Iterator<Item = IStr> {
    children::<DictEntry>(&self.0).filter_map(|expr| expr.key())
  }

  pub fn values(&self) -> impl Iterator<Item = Expr> {
    children::<DictEntry>(&self.0).filter_map(|expr| expr.value())
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct DictEntry(RedNode);

impl DictEntry {
  pub fn key(&self) -> Option<IStr> {
    self
      .0
      .children()
      .find(|child| child.kind() == SyntaxKind::DictEntryKey)
      .map(|node| node.text())
  }

  pub fn value(&self) -> Option<Expr> {
    let red_node = self
      .0
      .children()
      .find(|child| child.kind() == SyntaxKind::DictEntryValue)?;
    child::<Expr>(&red_node)
  }

  pub fn entry(&self) -> Option<(IStr, Expr)> {
    Some((self.key()?, self.value()?))
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct StringLit(RedNode);

impl StringLit {
  pub fn is_interpolated(&self) -> bool {
    self
      .0
      .children()
      .any(|child| child.kind() == SyntaxKind::InterpFragment)
  }

  pub fn plain_value(&self) -> Option<IStr> {
    if self.is_interpolated() {
      return None;
    }
    let fragments: Vec<IStr> = self
      .fragments()
      .filter_map(|fragment| match fragment {
        Either::Left(string) => Some(string),
        _ => None,
      })
      .collect();
    if fragments.len() == 1 {
      Some(fragments.into_iter().next().unwrap())
    } else {
      let joined: String = fragments.iter().map(|string| string.as_str()).collect();
      Some(IStr::new(&joined))
    }
  }

  pub fn fragments(&self) -> impl Iterator<Item = Either<IStr, InterpFragment>> {
    self.0.children().filter_map(|child| match child.kind() {
      SyntaxKind::DqStrContent | SyntaxKind::SqStrContent => {
        let raw = child.as_token()?.text()?.to_string();
        Some(Either::Left(IStr::new(&unescape(&raw).unwrap_or(raw))))
      }
      SyntaxKind::YamlLiteralBlockStrLit => Some(Either::Left(extract_literal_block(&child))),
      SyntaxKind::YamlFoldedBlockStrLit => Some(Either::Left(extract_folded_block(&child))),
      SyntaxKind::InterpFragment => Some(Either::Right(InterpFragment(child))),
      // Inline math/code inside a string is preserved as display text
      SyntaxKind::MathLit => {
        let value = MathLit(child).value()?;
        Some(Either::Left(IStr::new(&format!("${}$", value))))
      }
      SyntaxKind::CodeLit => {
        let value = CodeLit(child).value()?;
        Some(Either::Left(value))
      }
      _ => None,
    })
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct InterpFragment(RedNode);

impl InterpFragment {
  pub fn expr(&self) -> Option<Expr> {
    child::<Expr>(&self.0)
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MathLit(RedNode);

impl MathLit {
  pub fn value(&self) -> Option<IStr> {
    child::<InlineMath>(&self.0)
      .and_then(|node| node.value())
      .or_else(|| child::<MathBlock>(&self.0).and_then(|node| node.value()))
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct CodeLit(RedNode);

impl CodeLit {
  pub fn label(&self) -> Option<IStr> {
    child::<CodeBlock>(&self.0).and_then(|node| node.label())
  }

  pub fn value(&self) -> Option<IStr> {
    child::<InlineCode>(&self.0)
      .and_then(|node| node.value())
      .or_else(|| child::<CodeBlock>(&self.0).and_then(|node| node.value()))
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct NumberLit(RedNode);

impl NumberLit {
  pub fn value(&self) -> Option<f64> {
    self
      .0
      .children()
      .find(|child| child.kind() == SyntaxKind::Number)?
      .as_token()?
      .text_str()?
      .parse()
      .ok()
  }

  pub fn raw_text(&self) -> Option<IStr> {
    self
      .0
      .children()
      .find(|child| child.kind() == SyntaxKind::Number)?
      .as_token()?
      .text()
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct IdentLit(RedNode);

impl IdentLit {
  pub fn value(&self) -> Option<IStr> {
    self
      .0
      .children()
      .find(|child| child.kind() == SyntaxKind::Ident)?
      .as_token()?
      .text()
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct InlineMath(RedNode);

impl InlineMath {
  pub fn value(&self) -> Option<IStr> {
    let text = self.0.text();
    let text = text.as_str();
    let fence_count = text.chars().take_while(|char| *char == '$').count();
    // Strip opening and closing fence
    let content = text.get(fence_count..text.len().checked_sub(fence_count)?)?;
    Some(IStr::new(content))
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct MathBlock(RedNode);

impl MathBlock {
  pub fn value(&self) -> Option<IStr> {
    let text = self.0.text();
    let text = text.as_str();
    let fence_count = text.chars().take_while(|char| *char == '$').count();
    // Skip opening fence then the newline
    let after_fence = text.get(fence_count..)?;
    let content_start = after_fence.find('\n')? + 1;
    let content = after_fence.get(content_start..)?;
    // Strip closing fence
    let content = content.get(..content.len().checked_sub(fence_count)?)?;
    Some(IStr::new(content))
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct InlineCode(RedNode);

impl InlineCode {
  pub fn value(&self) -> Option<IStr> {
    let text = self.0.text();
    let text = text.as_str();
    let fence_count = text.chars().take_while(|char| *char == '`').count();
    let content = text.get(fence_count..text.len().checked_sub(fence_count)?)?;
    Some(IStr::new(content))
  }
}

#[derive(Clone, PartialEq, Eq, Hash, AstNode)]
pub struct CodeBlock(RedNode);

pub struct CodeLineRange {
  pub start: usize,
  pub end: usize,
}

impl CodeBlock {
  // Full label text after the opening fence (e.g. "js{1,3,5-8}")
  pub fn label(&self) -> Option<IStr> {
    let text = self.0.text();
    let text = text.as_str();
    let fence_count = text.chars().take_while(|char| *char == '`').count();
    let after_fence = text.get(fence_count..)?;
    let label_end = after_fence.find('\n')?;
    let label = after_fence.get(..label_end)?.trim();
    if label.is_empty() {
      None
    } else {
      Some(IStr::new(label))
    }
  }

  // Language identifier without the range indicator (e.g. "js" from "js{1,3}")
  pub fn language(&self) -> Option<String> {
    let label = self.label()?;
    let label = label.as_str();
    let lang = match label.find('{') {
      Some(index) => label[..index].trim(),
      None => label.trim(),
    };
    if lang.is_empty() {
      None
    } else {
      Some(lang.to_string())
    }
  }

  // Parsed line ranges from the range indicator (e.g. {1,3,5-8} -> [(1,1), (3,3), (5,8)])
  pub fn line_ranges(&self) -> Option<Vec<CodeLineRange>> {
    let label = self.label()?;
    let label = label.as_str();
    let start = label.find('{')?;
    let end = label.find('}')?;
    let inner = label.get(start + 1..end)?.trim();
    if inner.is_empty() {
      return None;
    }

    let mut ranges = Vec::new();
    for part in inner.split(',') {
      let part = part.trim();
      if let Some(dash) = part.find('-') {
        let start_line = part[..dash].trim().parse::<usize>().ok()?;
        let end_line = part[dash + 1..].trim().parse::<usize>().ok()?;
        ranges.push(CodeLineRange {
          start: start_line,
          end: end_line,
        });
      } else {
        let line = part.parse::<usize>().ok()?;
        ranges.push(CodeLineRange {
          start: line,
          end: line,
        });
      }
    }

    Some(ranges)
  }

  // Extract named props from {}, skipping numeric ranges
  // e.g. {1,3 title=foo.ts line-numbers} -> [("title", Some("foo.ts")), ("line-numbers", None)]
  pub fn props(&self) -> Vec<(String, Option<String>)> {
    let label = match self.label() {
      Some(label) => label,
      None => return Vec::new(),
    };
    let label = label.as_str();
    let start = match label.find('{') {
      Some(index) => index,
      None => return Vec::new(),
    };
    let end = match label.find('}') {
      Some(index) => index,
      None => return Vec::new(),
    };
    let inner = match label.get(start + 1..end) {
      Some(string) => string.trim(),
      None => return Vec::new(),
    };
    if inner.is_empty() {
      return Vec::new();
    }

    parse_code_block_props(inner)
  }

  /// Get the title from {title="..."} or {title=...}
  pub fn title(&self) -> Option<String> {
    self.get_prop("title")
  }

  /// Check if line-numbers flag is set
  pub fn has_line_numbers(&self) -> bool {
    self.props().iter().any(|(key, _)| key == "line-numbers")
  }

  /// Get a named prop value, stripping surrounding quotes
  fn get_prop(&self, name: &str) -> Option<String> {
    self
      .props()
      .iter()
      .find(|(key, _)| key == name)
      .and_then(|(_, value)| value.clone())
      .map(|value| value.to_string())
  }

  pub fn value(&self) -> Option<IStr> {
    let text = self.0.text();
    let text = text.as_str();
    let fence_count = text.chars().take_while(|char| *char == '`').count();
    // Skip opening fence and optional language tag, then the newline
    let after_fence = text.get(fence_count..)?;
    let content_start = after_fence.find('\n')? + 1;
    let content = after_fence.get(content_start..)?;
    // Strip closing fence
    let content = content.get(..content.len().checked_sub(fence_count)?)?;
    Some(IStr::new(content))
  }
}

// Extract the content from a block scalar node by processing its raw text
// The raw text is the full node text, e.g. ` |\n  line one\n  line two\n`
// Content starts after the first newline
// Indent size is the number of leading spaces on the first content line
fn block_scalar_content(node: &RedNode) -> (Vec<String>, usize) {
  let raw = node.text();
  let raw = raw.as_str();

  // Skip past the `|`/`>` marker and the newline that follows it
  let content_start = match raw.find('\n') {
    Some(position) => position + 1,
    None => return (vec![], 0),
  };
  let content = &raw[content_start..];

  // Determine indent from the leading spaces of the first non-empty line
  let indent_size = content
    .lines()
    .find(|left| !left.trim().is_empty())
    .map_or(0, |left| left.len() - left.trim_start_matches(' ').len());

  let lines = content.lines().map(|line| line.to_string()).collect();
  (lines, indent_size)
}

fn strip_indent(line: &str, indent_size: usize) -> &str {
  if line.len() >= indent_size && line.starts_with(' ') {
    &line[indent_size..]
  } else {
    line.trim_start_matches(' ')
  }
}

// Reconstruct a literal block string (`|`): preserve newlines, strip indentation
fn extract_literal_block(node: &RedNode) -> IStr {
  let (lines, indent_size) = block_scalar_content(node);
  let mut result = String::new();

  for line in &lines {
    result.push_str(strip_indent(line, indent_size));
    result.push('\n');
  }

  // Clip chomping: keep exactly one trailing newline
  while result.ends_with("\n\n") {
    result.pop();
  }

  IStr::new(&result)
}

// Reconstruct a folded block string (`>`): fold newlines into spaces,
// blank lines become paragraph breaks
fn extract_folded_block(node: &RedNode) -> IStr {
  let (lines, indent_size) = block_scalar_content(node);

  // Drop trailing blank lines
  let last_non_blank = lines
    .iter()
    .rposition(|line| !strip_indent(line, indent_size).is_empty());
  let lines = match last_non_blank {
    Some(position) => &lines[..=position],
    None => return IStr::new("\n"),
  };

  let mut result = String::new();
  let mut pending_space = false;

  for line in lines {
    let stripped = strip_indent(line, indent_size);
    if stripped.is_empty() {
      result.push('\n');
      pending_space = false;
    } else {
      if pending_space {
        result.push(' ');
      }
      result.push_str(stripped);
      pending_space = true;
    }
  }

  result.push('\n');
  IStr::new(&result)
}

/// Parse code block props from the content inside `{...}`
/// Supports: numeric ranges (skipped), `key=value`, `key="value with spaces"`, `key='value'`, flags
fn parse_code_block_props(input: &str) -> Vec<(String, Option<String>)> {
  let mut props = Vec::new();
  let mut remaining = input.trim();

  while !remaining.is_empty() {
    // Skip leading whitespace
    remaining = remaining.trim_start();
    if remaining.is_empty() {
      break;
    }

    // Skip numeric ranges (e.g. "1,3" or "5-8")
    if remaining.starts_with(|character: char| character.is_ascii_digit()) {
      match remaining.find(|character: char| character.is_whitespace()) {
        Some(end) => remaining = &remaining[end..],
        None => break,
      }
      continue;
    }

    // Parse key (letters, digits, hyphens, underscores)
    let key_end = remaining
      .find(|character: char| character == '=' || character.is_whitespace())
      .unwrap_or(remaining.len());
    let key = remaining[..key_end].to_string();
    remaining = &remaining[key_end..];

    if remaining.starts_with('=') {
      remaining = &remaining[1..]; // skip =

      if remaining.starts_with('"') || remaining.starts_with('\'') {
        // Quoted value - find matching close quote
        let quote = remaining.as_bytes()[0] as char;
        remaining = &remaining[1..]; // skip opening quote
        let close = remaining.find(quote).unwrap_or(remaining.len());
        let value = remaining[..close].to_string();
        remaining = if close < remaining.len() {
          &remaining[close + 1..]
        } else {
          ""
        };
        props.push((key, Some(value)));
      } else {
        // Unquoted value - until whitespace
        let end = remaining
          .find(|character: char| character.is_whitespace())
          .unwrap_or(remaining.len());
        let value = remaining[..end].to_string();
        remaining = &remaining[end..];
        props.push((key, Some(value)));
      }
    } else {
      // Flag prop (no value)
      props.push((key, None));
    }
  }

  props
}

#[cfg(test)]
mod tests {
  use super::parse_code_block_props;

  /* empty input */

  // empty and whitespace-only strings produce no props
  #[test]
  fn code_block_props_empty_input_should_return_empty() {
    assert!(parse_code_block_props("").is_empty());
    assert!(parse_code_block_props("  ").is_empty());
  }

  /* numeric range entries */

  // numeric range tokens are skipped, not returned as props
  #[test]
  fn code_block_props_numeric_ranges_should_be_skipped() {
    let props = parse_code_block_props("1,3,5-8");
    assert!(props.is_empty(), "numeric ranges should be skipped");
  }

  /* title prop */

  // double-quoted title value is returned without surrounding quotes
  #[test]
  fn code_block_props_title_double_quoted_should_return_unquoted_value() {
    let props = parse_code_block_props(r#"title="foo.ts""#);
    assert_eq!(props, vec![("title".into(), Some("foo.ts".into()))]);
  }

  // single-quoted title value is returned without surrounding quotes
  #[test]
  fn code_block_props_title_single_quoted_should_return_unquoted_value() {
    let props = parse_code_block_props("title='foo.ts'");
    assert_eq!(props, vec![("title".into(), Some("foo.ts".into()))]);
  }

  // unquoted title value is returned as-is
  #[test]
  fn code_block_props_title_unquoted_should_return_value() {
    let props = parse_code_block_props("title=foo.ts");
    assert_eq!(props, vec![("title".into(), Some("foo.ts".into()))]);
  }

  // title value with spaces inside quotes is preserved
  #[test]
  fn code_block_props_title_with_spaces_should_preserve_spaces() {
    let props = parse_code_block_props(r#"title="System Architecture""#);
    assert_eq!(
      props,
      vec![("title".into(), Some("System Architecture".into()))]
    );
  }

  // extracted value must not contain quote characters
  #[test]
  fn code_block_props_title_value_should_not_contain_quotes() {
    let props = parse_code_block_props(r#"title="hello world""#);
    let (_, value) = &props[0];
    let value = value.as_ref().unwrap();
    assert!(
      !value.contains('"'),
      "value should not contain quotes: {value}"
    );
  }

  /* flag props */

  // flag without a value is returned with None
  #[test]
  fn code_block_props_flag_should_return_none_value() {
    let props = parse_code_block_props("line-numbers");
    assert_eq!(props, vec![("line-numbers".into(), None)]);
  }

  // flag with a value is returned with that value
  #[test]
  fn code_block_props_flag_with_value_should_return_value() {
    let props = parse_code_block_props("line-numbers=5");
    assert_eq!(props, vec![("line-numbers".into(), Some("5".into()))]);
  }

  /* mixed annotations */

  // ranges are skipped while title and flag props are returned in order
  #[test]
  fn code_block_props_mixed_ranges_title_flag_should_return_non_range_props() {
    let props = parse_code_block_props(r#"1,3 title="vite.config.ts" line-numbers"#);
    assert_eq!(
      props,
      vec![
        ("title".into(), Some("vite.config.ts".into())),
        ("line-numbers".into(), None),
      ]
    );
  }
}
