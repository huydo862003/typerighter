use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;

/* diagnostic cases */
// extending a schema that cannot be resolved emits an UnresolvedExtends diagnostic
#[test]
fn extends_with_unresolved_parent_should_emit_diagnostic() {
  let (db, project, file) =
    load_local_vault(file!(), "../fixtures/extends_vault", "_types/Child.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: Child
diagnostics:
  - [unresolved-extends] Cannot resolve extended schema ' NonExistent'"#
  );
}

// a circular extends chain emits a CircularExtension diagnostic
#[test]
fn extends_with_circular_chain_should_emit_diagnostic() {
  let (db, project, file) =
    load_local_vault(file!(), "../fixtures/extends_vault", "_types/CycleA.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: CycleA
diagnostics:
  - [circular-extension] Circular extension chain involving 'CycleA': CycleA -> CycleB -> CycleA"#
  );
}

// extending a builtin type emits an UnresolvedExtends diagnostic
#[test]
fn extends_with_builtin_parent_should_emit_unresolved_diagnostic() {
  // _extends: string is not a user-defined schema so it should fail
  let (db, project, file) = load_local_vault(
    file!(),
    "../fixtures/extends_vault",
    "_types/ExtendsBuiltin.td",
  );
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: ExtendsBuiltin
diagnostics:
  - [unresolved-extends] Cannot resolve extended schema ' string'"#
  );
}

// overriding an inherited field with a wider type emits a FieldRefinementViolation diagnostic
#[test]
fn extends_with_field_widening_should_emit_refinement_violation() {
  let (db, project, file) =
    load_local_vault(file!(), "../fixtures/extends_vault", "_types/WidenChild.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: WidenChild
diagnostics:
  - [field-refinement-violation] Field 'status' redefined with type 'number | string' which is not a subtype of 'string' from parent schema 'Parent'"#
  );
}
