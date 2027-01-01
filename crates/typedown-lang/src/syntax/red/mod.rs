//! The higher layer over green nodes
//! Which gives green node identity and the child nodes now contain a back pointers to their parents

use std::sync::Arc;
use std::{
  fmt::{self, Debug},
  hash::{Hash, Hasher},
  ops::Deref,
};

use crate::syntax::green::{GreenNode, node::SyntaxNode};
use crate::syntax::syntax_kind::SyntaxKind;
use typedown_types::istr::IStr;

struct RedNodeData {
  /// The start offset of this red node in the source code
  offset: usize,
  /// The parent pointer
  parent: Option<RedNode>,
  /// The underlying green child
  green: GreenNode,
}

#[derive(Clone)]
pub struct RedNode(Arc<RedNodeData>);

impl PartialEq for RedNode {
  fn eq(&self, other: &Self) -> bool {
    self.0.offset == other.0.offset && self.0.green == other.0.green
  }
}

impl Eq for RedNode {}

impl Hash for RedNode {
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.0.offset.hash(state);
    self.0.green.hash(state);
  }
}

impl Debug for RedNode {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("RedNode")
      .field("offset", &self.0.offset)
      .field("green", &self.0.green)
      .finish()
  }
}

impl RedNode {
  pub fn new_root(root: SyntaxNode) -> RedNode {
    RedNode(Arc::new(RedNodeData {
      offset: 0,
      parent: None,
      green: GreenNode::from_node(root),
    }))
  }

  pub fn from_green(offset: usize, green: GreenNode) -> RedNode {
    RedNode(Arc::new(RedNodeData {
      offset,
      parent: None,
      green,
    }))
  }

  /// Walk up the parent chain to find the root node
  pub fn root(&self) -> RedNode {
    let mut current = self.clone();
    while let Some(parent) = current.parent() {
      current = parent;
    }
    current
  }

  /// Borrow the underlying green child slice without allocating RedNodes
  #[inline]
  pub fn green_children(&self) -> &[GreenNode] {
    self
      .0
      .green
      .as_node()
      .map(|node| node.children())
      .unwrap_or(&[])
  }

  /// Find a descendant node at the given offset. Walks depth-first
  /// Returns the deepest node whose offset matches
  pub fn find_at_offset(&self, target_offset: usize) -> Option<RedNode> {
    if self.start_offset() == target_offset {
      return Some(self.clone());
    }
    let mut offset = self.start_offset();
    for child in self.green_children() {
      let len = child.text_len();
      if target_offset >= offset && target_offset < offset + len {
        let red_child = RedNode(Arc::new(RedNodeData {
          offset,
          parent: Some(self.clone()),
          green: child.clone(),
        }));
        return red_child.find_at_offset(target_offset);
      }
      offset += len;
    }
    None
  }

  pub fn kind(&self) -> SyntaxKind {
    self.0.green.kind()
  }

  pub fn parent(&self) -> Option<RedNode> {
    self.0.parent.clone()
  }

  /// Return true if any token under this node contains a non-whitespace character
  pub fn has_non_whitespace(&self) -> bool {
    fn check_green(green: &GreenNode) -> bool {
      match green.as_token() {
        Some(token) => token
          .text_str()
          .is_some_and(|text| text.chars().any(|ch| !ch.is_whitespace())),
        None => green
          .as_node()
          .is_some_and(|node| node.children().iter().any(check_green)),
      }
    }
    check_green(&self.0.green)
  }

  /// Return the text of this node as an IStr without allocating when it is or wraps a single token
  pub fn text(&self) -> IStr {
    if let Some(token) = self.0.green.as_token()
      && let Some(text) = token.text()
    {
      return text;
    }
    let children = self.green_children();
    if children.len() == 1
      && let Some(token) = children[0].as_token()
      && let Some(text) = token.text()
    {
      return text;
    }
    IStr::new(&self.collect_text())
  }

  /// Collect all token text under this node into a String
  fn collect_text(&self) -> String {
    fn write_green_text(green: &GreenNode, out: &mut String) {
      match green.as_token() {
        Some(token) => out.push_str(token.text_str().unwrap_or("")),
        None => {
          if let Some(node) = green.as_node() {
            for child in node.children() {
              write_green_text(child, out);
            }
          }
        }
      }
    }

    let mut out = String::with_capacity(self.text_len());
    write_green_text(&self.0.green, &mut out);
    out
  }

  pub fn start_offset(&self) -> usize {
    self.0.offset
  }

  pub fn end_offset(&self) -> usize {
    self.0.offset + self.0.green.text_len()
  }

  pub fn text_len(&self) -> usize {
    self.0.green.text_len()
  }

  /// Leading trivia nodes (whitespace, indent, comment before content)
  pub fn leading_trivia(&self) -> Vec<RedNode> {
    self
      .children()
      .take_while(|child| child.kind().is_trivia())
      .collect()
  }

  /// Trailing trivia nodes (whitespace, newline, comment after content)
  pub fn trailing_trivia(&self) -> Vec<RedNode> {
    let children: Vec<_> = self.children().collect();
    children
      .into_iter()
      .rev()
      .take_while(|child| child.kind().is_trivia())
      .collect::<Vec<_>>()
      .into_iter()
      .rev()
      .collect()
  }

  /// Offset and length excluding leading/trailing trivia tokens
  pub fn trimmed_range(&self) -> (usize, usize) {
    let green_children = self.green_children();
    let mut start = self.start_offset();
    let mut offset = self.start_offset();
    let mut found = false;
    let mut end = self.end_offset();
    for child in green_children {
      let len = child.text_len();
      if !child.kind().is_trivia() {
        if !found {
          start = offset;
          found = true;
        }
        end = offset + len;
      }
      offset += len;
    }
    (start, end - start)
  }

  pub fn children(&self) -> RedNodeChildren {
    let green_node = self.0.green.as_node();
    RedNodeChildren {
      parent: self.clone(),
      green_node: green_node.cloned(),
      index: 0,
      offset: self.0.offset,
    }
  }
}

impl Deref for RedNode {
  type Target = GreenNode;

  fn deref(&self) -> &Self::Target {
    &self.0.green
  }
}

/// A lazy iterator over a RedNode's children
pub struct RedNodeChildren {
  parent: RedNode,
  green_node: Option<SyntaxNode>,
  index: usize,
  offset: usize,
}

impl Iterator for RedNodeChildren {
  type Item = RedNode;

  #[inline]
  fn next(&mut self) -> Option<RedNode> {
    let children = self.green_node.as_ref()?.children();
    let child = children.get(self.index)?;
    let child_offset = self.offset;
    self.offset += child.text_len();
    self.index += 1;
    Some(RedNode(Arc::new(RedNodeData {
      offset: child_offset,
      parent: Some(self.parent.clone()),
      green: child.clone(),
    })))
  }

  #[inline]
  fn size_hint(&self) -> (usize, Option<usize>) {
    let remaining = self
      .green_node
      .as_ref()
      .map(|node| node.children().len().saturating_sub(self.index))
      .unwrap_or(0);
    (remaining, Some(remaining))
  }
}
