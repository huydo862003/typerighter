//! Cursor classification: the single place that decides where the cursor is
//!
//! `classify` returns exactly one `CursorPosition`
//! Precedence is the order of the checks in it

use typedown_lang::syntax::ast::YamlMappingEntry;
use typedown_lang::syntax::ast::{AstNode, BinaryExpr, CallExpr, YamlOpKind};
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;
use typedown_types::istr::IStr;

use crate::core::utils::ast::{containing_fref_expr, find_ancestor, is_in_mapping_value_position};
use crate::lsp::service::utils::cursor::CursorContext;

pub(super) enum CursorPosition {
  /// Opening fence line of a code block
  CodeBlockFence,
  /// `:::` or `[[` label; `builtin_callouts` is false for the `[[` shorthand
  ContainerLabel { builtin_callouts: bool },
  /// Inside a container's `{...}` props
  ContainerProps { container: RedNode },
  /// On a `===` slot separator line
  ContainerSlot { separator: RedNode },
  /// Value of `_type`
  TypeName,
  /// After the `.` of `lhs.|`
  MemberAccess { binary: BinaryExpr },
  /// Inside the argument of `fref(...)`
  FrefArg,
  /// Inside the second (field name) argument of `follow_back(Schema, ...)`
  FollowBackFieldArg { call: RedNode },
  /// Inside the first (field name) argument of `follow(...)`
  FollowFieldArg { call: RedNode },
  /// String inside the `_imports` mapping
  ImportsValue,
  /// Inside `${...}`
  Interpolation,
  /// Any expression after `key:`, in a list item, dict value or call argument
  Value,
  /// Key position (or blank line) inside a mapping
  FieldKey,
  /// Inside `[text][<cursor>]`
  ReferenceLinkLabel,
  /// Inside `[label]: <cursor>`
  ReferenceLinkDefinitionUrl,
  /// Inside the target part of `[[<cursor>]]` or `[[<cursor>|display]]`
  WikiLinkTarget,
  /// Inside `[^<cursor>]` footnote reference
  FootnoteLabel,
  /// After `:` in markdown body for emoji shortcodes
  Emoji,
}

/// `None` means there is nothing to complete here
pub(super) fn classify(ctx: &CursorContext) -> Option<CursorPosition> {
  let node = &ctx.node;

  if node.kind() == SyntaxKind::CodeBlock {
    return Some(CursorPosition::CodeBlockFence);
  }
  if find_ancestor(node, SyntaxKind::MdReferenceLink).is_some() {
    return Some(CursorPosition::ReferenceLinkLabel);
  }
  if find_ancestor(node, SyntaxKind::MdLinkReferenceDefinition).is_some() {
    return Some(CursorPosition::ReferenceLinkDefinitionUrl);
  }
  // No completions inside other code or math tokens
  if matches!(
    node.kind(),
    SyntaxKind::InlineCode | SyntaxKind::InlineMath | SyntaxKind::MathBlock
  ) {
    return None;
  }

  // Emoji shortcode completion: on `:` symbol or partial `:name` in body
  if is_emoji_position(node) {
    return Some(CursorPosition::Emoji);
  }

  if find_ancestor(node, SyntaxKind::MdFootnoteRef).is_some() {
    return Some(CursorPosition::FootnoteLabel);
  }

  if find_ancestor(node, SyntaxKind::MdWikiLink).is_some() {
    return Some(CursorPosition::WikiLinkTarget);
  }

  if let Some(position) = container_label(node)
    .or_else(|| container_props(node))
    .or_else(|| container_slot(node))
  {
    return Some(position);
  }
  if is_typ_value_position(node) {
    return Some(CursorPosition::TypeName);
  }
  if let Some(binary) = member_access(node) {
    return Some(CursorPosition::MemberAccess { binary });
  }
  if containing_fref_expr(node).is_some() {
    return Some(CursorPosition::FrefArg);
  }
  if let Some(call) = is_follow_back_field_arg(node) {
    return Some(CursorPosition::FollowBackFieldArg { call });
  }
  if let Some(call) = is_follow_field_arg(node) {
    return Some(CursorPosition::FollowFieldArg { call });
  }
  if is_imports_value_position(node) {
    return Some(CursorPosition::ImportsValue);
  }
  if is_interp_position(node) {
    return Some(CursorPosition::Interpolation);
  }
  if is_in_mapping_value_position(node) {
    return Some(CursorPosition::Value);
  }
  find_ancestor(node, SyntaxKind::YamlMapping).map(|_| CursorPosition::FieldKey)
}

fn container_label(node: &RedNode) -> Option<CursorPosition> {
  let parent_kind = node.parent().map(|parent| parent.kind());
  let is_block_label = node.kind() == SyntaxKind::MdSymbol
    && node.text() == ":::"
    && parent_kind == Some(SyntaxKind::MdContainerBlock);
  let is_shorthand_label = parent_kind == Some(SyntaxKind::MdContainerShorthand)
    && matches!(
      node.kind(),
      SyntaxKind::LBracket | SyntaxKind::RBracket | SyntaxKind::MdSymbol
    );
  let is_label_ident = node.kind() == SyntaxKind::Ident
    && matches!(
      parent_kind,
      Some(SyntaxKind::MdContainerBlock | SyntaxKind::MdContainerShorthand)
    );

  (is_block_label || is_shorthand_label || is_label_ident).then_some(
    CursorPosition::ContainerLabel {
      builtin_callouts: !is_shorthand_label,
    },
  )
}

fn container_props(node: &RedNode) -> Option<CursorPosition> {
  let prop_block = find_ancestor(node, SyntaxKind::MdContainerPropBlock)?;
  let container = prop_block.parent()?;
  matches!(
    container.kind(),
    SyntaxKind::MdContainerBlock | SyntaxKind::MdContainerShorthand
  )
  .then_some(CursorPosition::ContainerProps { container })
}

fn container_slot(node: &RedNode) -> Option<CursorPosition> {
  let separator = if node.kind() == SyntaxKind::MdContainerSlotSeparator {
    node.clone()
  } else {
    find_ancestor(node, SyntaxKind::MdContainerSlotSeparator)?
  };
  Some(CursorPosition::ContainerSlot { separator })
}

fn member_access(node: &RedNode) -> Option<BinaryExpr> {
  let binary = BinaryExpr::cast(find_ancestor(node, SyntaxKind::BinaryExpr)?)?;
  matches!(binary.op()?.kind()?, YamlOpKind::Dot).then_some(binary)
}

// Returns true if the cursor is inside the value of a _typ mapping entry
fn is_typ_value_position(node: &RedNode) -> bool {
  let Some(entry) = find_ancestor(node, SyntaxKind::YamlMappingEntry) else {
    return false;
  };
  YamlMappingEntry::cast(entry).and_then(|typed| typed.key())
    == Some(typedown_types::istr::IStr::constant_builtin_type())
}

// Returns true if the cursor is inside a ${} interpolation
fn is_interp_position(node: &RedNode) -> bool {
  find_ancestor(node, SyntaxKind::InterpFragment).is_some()
}

// Returns true if the cursor is inside a string value inside an _imports mapping
fn is_imports_value_position(node: &RedNode) -> bool {
  // Must be inside a StringLit or directly in a mapping entry value
  let string_lit = find_ancestor(node, SyntaxKind::StringLit);
  let search_start = string_lit.as_ref().unwrap_or(node);
  // The string is wrapped in a YamlMappingEntry
  let Some(entry) = find_ancestor(search_start, SyntaxKind::YamlMappingEntry) else {
    return false;
  };
  // The parent of that entry is a YamlMapping (the _imports block value)
  let Some(mapping) = entry.parent() else {
    return false;
  };
  if mapping.kind() != SyntaxKind::YamlMapping {
    return false;
  }
  // The mapping is the value of an outer entry with key _imports
  let Some(outer_entry) = mapping.parent().and_then(|value| value.parent()) else {
    return false;
  };
  if outer_entry.kind() != SyntaxKind::YamlMappingEntry {
    return false;
  }
  YamlMappingEntry::cast(outer_entry).and_then(|typed| typed.key())
    == Some(typedown_types::istr::IStr::constant_builtin_imports())
}

// Cursor is in a markdown body position where `:` was typed (emoji trigger)
fn is_emoji_position(node: &RedNode) -> bool {
  // On an MdEmoji token (already valid shortcode)
  if node.kind() == SyntaxKind::MdEmoji {
    return true;
  }
  // On a `:` MdSymbol inside a markdown body context
  if node.kind() == SyntaxKind::MdSymbol && node.text() == ":" {
    return find_ancestor(node, SyntaxKind::MdBody).is_some()
      || find_ancestor(node, SyntaxKind::MdParagraph).is_some()
      || find_ancestor(node, SyntaxKind::MdHeading).is_some();
  }
  // On text/ident right after a `:` (user is typing the name)
  if matches!(node.kind(), SyntaxKind::Ident | SyntaxKind::MdText)
    && let Some(parent) = node.parent()
  {
    let mut previous_kind = None;
    let mut previous_text = String::new();
    for child in parent.children() {
      if child.start_offset() == node.start_offset() {
        if previous_kind == Some(SyntaxKind::MdSymbol) && previous_text == ":" {
          return true;
        }
        break;
      }
      previous_kind = Some(child.kind());
      previous_text = child.text().as_str().to_string();
    }
  }
  false
}

// Return the method/function name of a callee (handles both `foo(...)` and `lhs.foo(...)`)
fn get_callee_name(callee: &RedNode) -> IStr {
  if let Some(binary) = BinaryExpr::cast(callee.clone())
    && matches!(binary.op().and_then(|op| op.kind()), Some(YamlOpKind::Dot))
    && let Some(right) = binary.right()
  {
    return right.syntax().text();
  }
  callee.text()
}

// Detect when the cursor is inside the second argument of `follow_back(Schema, <cursor>)`
fn is_follow_back_field_arg(node: &RedNode) -> Option<RedNode> {
  let call_node = find_ancestor(node, SyntaxKind::CallExpr)?;
  let call_expr = CallExpr::cast(call_node.clone())?;
  let callee = call_expr.callee()?;
  if get_callee_name(callee.syntax()) != IStr::constant_follow_back() {
    return None;
  }
  // Only trigger inside the second argument (after the comma)
  let comma = call_node.children().find(|child| child.text() == ",")?;
  if node.start_offset() <= comma.start_offset() {
    return None;
  }
  Some(call_node)
}

// Detect when the cursor is inside the first argument of `follow(<cursor>, ...)`
fn is_follow_field_arg(node: &RedNode) -> Option<RedNode> {
  let call_node = find_ancestor(node, SyntaxKind::CallExpr)?;
  let call_expr = CallExpr::cast(call_node.clone())?;
  let callee = call_expr.callee()?;
  if get_callee_name(callee.syntax()) != IStr::constant_follow() {
    return None;
  }
  // Only trigger inside the first argument (before any comma)
  if let Some(comma) = call_node.children().find(|child| child.text() == ",")
    && node.start_offset() > comma.start_offset()
  {
    return None;
  }
  Some(call_node)
}
