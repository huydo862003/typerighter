use std::fmt::Display;
use typedown_macros::specialize;

#[test]
fn specialize_value_should_dispatch_to_trait_arm_when_implemented() {
  let value = 42i32;
  let result = specialize!(value {
    where Display => "display";
    default => "other";
  });
  assert_eq!(result, "display");
}

#[test]
fn specialize_value_should_dispatch_to_default_arm_when_unimplemented() {
  struct Opaque;
  let value = Opaque;
  let result = specialize!(value {
    where Display => "display";
    default => "other";
  });
  assert_eq!(result, "other");
}

#[test]
fn specialize_type_should_dispatch_to_trait_arm_when_implemented() {
  let result = specialize!(type i32 {
    where Display => "display";
    default => "other";
  });
  assert_eq!(result, "display");
}

#[test]
fn specialize_type_should_dispatch_to_default_arm_when_unimplemented() {
  struct Opaque;
  let result = specialize!(type Opaque {
    where Display => "display";
    default => "other";
  });
  assert_eq!(result, "other");
}

#[test]
fn specialize_should_allow_capturing_outer_scope_variables() {
  let mut buffer: Vec<String> = Vec::new();
  let value = 42i32;
  specialize!(value {
    where Display => buffer.push(format!("{}", value));
    default => buffer.push("opaque".to_string());
  });
  assert_eq!(buffer, vec!["42"]);
}
