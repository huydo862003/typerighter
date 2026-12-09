use std::hash::Hasher;

use crate::syntax::green::cache::with_green_cache;
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;
use crate::{
  db::types::{FileHandle, FileMetadata},
  syntax::green::GreenNode,
};

use typedown_incremental::{
  Decodable, Decoder, Encodable, Encoder, QueryDatabase, StableHash, StableHasher,
};

// GreenNode (interned)
fn encode_green_node(node: &GreenNode, encoder: &mut Encoder) -> u32 {
  let hint = Some(node.as_ptr() as u32);
  if let Some(index) = hint.and_then(|hint| encoder.get_intern_blob_index_fast::<GreenNode>(hint)) {
    return index;
  }

  if node.is_node() {
    let syntax_node = node.as_node().unwrap();
    let children = syntax_node.children();
    let mut child_indices = Vec::with_capacity(children.len());
    for child in children {
      child_indices.push(encode_green_node(child, encoder));
    }
    let mut blob = Vec::new();
    blob.push(0); // tag: node
    blob.extend_from_slice(&(syntax_node.kind() as u16).to_le_bytes());
    blob.extend_from_slice(&(child_indices.len() as u32).to_le_bytes());
    for index in &child_indices {
      blob.extend_from_slice(&index.to_le_bytes());
    }
    encoder.intern_blob::<GreenNode>(blob, hint)
  } else {
    let token = node.as_token().unwrap();
    let mut blob = Vec::new();
    blob.push(1); // tag: token
    blob.extend_from_slice(&(token.kind() as u16).to_le_bytes());
    let bytes = token.bytes();
    blob.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    blob.extend_from_slice(bytes);
    encoder.intern_blob::<GreenNode>(blob, hint)
  }
}

impl Encodable for GreenNode {
  fn encode(&self, buffer: &mut Vec<u8>, encoder: &mut Encoder) {
    let index = encode_green_node(self, encoder);
    encoder.emit_u32(buffer, index);
  }
}

fn decode_green_blob(index: usize, decoder: &Decoder) -> GreenNode {
  let blob = decoder.get_intern_blob(index as u32);
  let tag = blob[0];
  let kind_value = u16::from_le_bytes(blob[1..3].try_into().unwrap());

  let kind = SyntaxKind::from_repr(kind_value).expect("unknown SyntaxKind");

  match tag {
    0 => {
      let child_count = u32::from_le_bytes(blob[3..7].try_into().unwrap()) as usize;
      let mut children = Vec::with_capacity(child_count);
      for index in 0..child_count {
        let offset = 7 + index * 4;
        let child_index = u32::from_le_bytes(blob[offset..offset + 4].try_into().unwrap()) as usize;
        let child = decode_green_blob(child_index, decoder);
        children.push(child);
      }
      let syntax_node = with_green_cache(|cache| cache.node(kind, &children));
      GreenNode::from_node(syntax_node)
    }
    1 => {
      let byte_lenth = u32::from_le_bytes(blob[3..7].try_into().unwrap()) as usize;
      let bytes = &blob[7..7 + byte_lenth];
      let token = with_green_cache(|cache| cache.token(kind, bytes));
      GreenNode::from_token(token)
    }
    _ => panic!("unknown GreenNode tag {tag}"),
  }
}

impl Decodable for GreenNode {
  fn decode(data: &mut &[u8], decoder: &Decoder) -> Self {
    let index = decoder.read_u32(data) as usize;
    decode_green_blob(index, decoder)
  }
}

// RedNode
impl Encodable for RedNode {
  fn encode(&self, buffer: &mut Vec<u8>, encoder: &mut Encoder) {
    self.start_offset().encode(buffer, encoder);
    let root = self.root();
    (*root).encode(buffer, encoder);
  }
}

impl Decodable for RedNode {
  fn decode(data: &mut &[u8], decoder: &Decoder) -> Self {
    let offset = usize::decode(data, decoder);
    let green = GreenNode::decode(data, decoder);
    let root_node = green.as_node().expect("RedNode root must be a node");
    let root = RedNode::new_root(root_node.clone());
    root.find_at_offset(offset).unwrap_or(root)
  }
}

// StableHash impls

impl StableHash for FileMetadata {
  fn stable_hash<DB: QueryDatabase + ?Sized>(&self, db: &DB, hasher: &mut StableHasher) {
    self.mtime.stable_hash(db, hasher);
    self.ctime.stable_hash(db, hasher);
  }
}

impl StableHash for FileHandle {
  fn stable_hash<DB: QueryDatabase + ?Sized>(&self, db: &DB, hasher: &mut StableHasher) {
    std::mem::discriminant(self).stable_hash(db, hasher);
    match self {
      FileHandle::Path(path, metadata) => {
        path.stable_hash(db, hasher);
        metadata.stable_hash(db, hasher);
      }
      FileHandle::Content(path, content, metadata) => {
        path.stable_hash(db, hasher);
        content.stable_hash(db, hasher);
        metadata.stable_hash(db, hasher);
      }
    }
  }
}

// SyntaxKind

impl Encodable for SyntaxKind {
  fn encode(&self, buffer: &mut Vec<u8>, encoder: &mut Encoder) {
    encoder.emit_u16(buffer, *self as u16);
  }
}

impl Decodable for SyntaxKind {
  fn decode(data: &mut &[u8], decoder: &Decoder) -> Self {
    let value = decoder.read_u16(data);
    SyntaxKind::from_repr(value).expect("unknown SyntaxKind")
  }
}

impl StableHash for SyntaxKind {
  fn stable_hash<DB: QueryDatabase + ?Sized>(&self, _db: &DB, hasher: &mut StableHasher) {
    Hasher::write_u16(hasher, *self as u16);
  }
}

#[cfg(test)]
mod tests;
