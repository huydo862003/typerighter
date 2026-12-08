use crate::tests::utils::typecheck::typecheck_file;

/* properties field */

#[test]
// schema with no properties field is valid
fn typecheck_should_produce_no_errors_for_schema_without_properties() {
  let input = "schema_missing_properties.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// schema file with _types/MissingProperties.td is valid (properties is optional)
fn typecheck_should_produce_no_errors_for_schema_with_missing_properties_field() {
  let input = "_types/MissingProperties.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// schema with SimpleProps definition typechecks cleanly
fn typecheck_should_produce_no_errors_for_simple_props_schema() {
  let input = "_types/SimpleProps.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* invalid properties structure */

#[test]
// properties: 42 is not a mapping, emits field-typ-mismatch
fn typecheck_should_flag_properties_not_mapping() {
  let input = "_types/PropertiesNotMapping.td";
  let expected_output =
    r#"[field-typ-mismatch] Field 'properties' type mismatch: expected mapping"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* prop descriptor validation */

#[test]
// prop descriptor with extra field beyond type is accepted
fn typecheck_should_produce_no_errors_for_prop_descriptor_with_extra_field() {
  let input = "_types/PropDescriptorExtraField.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// prop descriptor missing required type field emits missing-required-field
fn typecheck_should_flag_prop_descriptor_missing_type() {
  let input = "_types/PropDescriptorMissingType.td";
  let expected_output = r#"[missing-required-field] Missing required field 'type'"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
