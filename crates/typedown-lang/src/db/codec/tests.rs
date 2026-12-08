use crate::db::TypedownDatabase;
use crate::syntax::diagnostic::TdDiagnostic;
use crate::syntax::green::GreenNode;
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;
use proptest::prelude::*;
use std::fmt::Debug;
use std::path::PathBuf;
use std::sync::Arc;
use typedown_incremental::{Decodable, Encodable};
use typedown_incremental::{Decoder, Encoder, QueryStorage};

/// Check that encode and decode return the original value
fn encode_decode_roundtrip<T: Encodable + Decodable + PartialEq + Debug>(value: &T) {
  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let mut buffer = Vec::new();
  let mut encoder = Encoder::new(&db);
  value.encode(&mut buffer, &mut encoder);
  let intern_blobs = encoder.finish();
  let decoder = Decoder::new(Arc::new(db.storage.clone()), Arc::new(intern_blobs));
  let mut data: &[u8] = &buffer;
  let decoded = T::decode(&mut data, &decoder);
  assert_eq!(*value, decoded);
}

/* Boolean encode/decode */

#[test]
fn encode_bool_false_correctly() {
  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let encoder = Encoder::new(&db);
  let mut buffer = Vec::new();
  encoder.emit_bool(&mut buffer, false);
  assert_eq!(buffer, vec![0]);
}

#[test]
fn encode_bool_true_correctly() {
  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let encoder = Encoder::new(&db);
  let mut buffer = Vec::new();
  encoder.emit_bool(&mut buffer, true);
  assert_eq!(buffer, vec![1]);
}

#[test]
fn decode_bool_false_correctly() {
  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let decoder = Decoder::new(Arc::new(db.storage.clone()), Arc::new(vec![]));
  let data: &[u8] = &[0];
  let mut data = data;
  assert!(!decoder.read_bool(&mut data));
}

#[test]
fn decode_bool_true_correctly() {
  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let decoder = Decoder::new(Arc::new(db.storage.clone()), Arc::new(vec![]));
  let data: &[u8] = &[1];
  let mut data = data;
  assert!(decoder.read_bool(&mut data));
}

proptest! {
  #[test]
  fn bool_roundtrip(value in any::<bool>()) {
    encode_decode_roundtrip(&value);
  }
}

/* Number encode/decode */

proptest! {
  #[test]
  fn char_rountrip(value in any::<char>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn u8_roundtrip(value in any::<u8>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn i8_roundtrip(value in any::<i8>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn i16_roundtrip(value in any::<i16>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn u16_roundtrip(value in any::<u16>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn i32_roundtrip(value in any::<i32>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn u32_roundtrip(value in any::<u32>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn i64_roundtrip(value in any::<i64>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn u64_roundtrip(value in any::<u64>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn i128_roundtrip(value in any::<i128>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn u128_roundtrip(value in any::<u128>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn usize_roundtrip(value in any::<usize>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn isize_roundtrip(value in any::<isize>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn f64_roundtrip(value in any::<f64>()) {
    encode_decode_roundtrip(&value);
  }
}

/* String and collection encode/decode */

proptest! {
  #[test]
  fn string_roundtrip(value in any::<String>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn pathbuf_roundtrip(value in any::<PathBuf>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn vec_u8_roundtrip(value in proptest::collection::vec(any::<u8>(), 0..100)) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn vec_i32_roundtrip(value in proptest::collection::vec(any::<i32>(), 0..100)) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn vec_string_roundtrip(value in proptest::collection::vec(any::<String>(), 0..20)) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn option_u32_roundtrip(value in any::<Option<u32>>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn option_string_roundtrip(value in any::<Option<String>>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn vec_option_i64_roundtrip(value in proptest::collection::vec(any::<Option<i64>>(), 0..50)) {
    encode_decode_roundtrip(&value);
  }
}

/* Compound types */

proptest! {
  #[test]
  fn unit_roundtrip(_value in proptest::strategy::Just(())) {
    encode_decode_roundtrip(&());
  }

  #[test]
  fn tuple1_roundtrip(value in any::<(i32,)>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn tuple2_roundtrip(value in any::<(i32, String)>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn tuple3_roundtrip(value in any::<(u8, bool, String)>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn box_roundtrip(value in any::<Box<i32>>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn either_roundtrip(value in prop_oneof![
    any::<i32>().prop_map(typedown_types::either::Either::<i32, String>::Left),
    any::<String>().prop_map(typedown_types::either::Either::<i32, String>::Right),
  ]) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn hashmap_roundtrip(value in proptest::collection::hash_map(any::<String>(), any::<i32>(), 0..20)) {
    encode_decode_roundtrip(&value);
  }
}

/* Syntax nodes */

proptest! {
  #[test]
  fn syntax_kind_roundtrip(value in any::<SyntaxKind>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn green_node_roundtrip(value in any::<GreenNode>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn red_node_roundtrip(value in any::<RedNode>()) {
    encode_decode_roundtrip(&value);
  }

  #[test]
  fn diagnostic_roundtrip(value in any::<TdDiagnostic>()) {
    encode_decode_roundtrip(&value);
  }
}
