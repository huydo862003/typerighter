use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_evaluate_typ;
use crate::tests::utils::fixture::load_local_vault;

/* diagnostic cases */
// extending a schema that cannot be resolved emits an UnresolvedExtends diagnostic
#[test]
fn extends_with_unresolved_parent_should_emit_diagnostic() {
  let (db, project, file) = load_local_vault(file!(), "extends_vault", "_types/Child.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema Child
  parent: Object
  fields:
    x: string
diagnostics:
  unresolved-extends [28..39]: Cannot resolve extended schema ' NonExistent'"#
  );
}

// a circular extends chain emits a CircularExtension diagnostic
#[test]
fn extends_with_circular_chain_should_emit_diagnostic() {
  let (db, project, file) = load_local_vault(file!(), "extends_vault", "_types/CycleA.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema CycleA
  parent: Object
  fields:
    a: string
diagnostics:
  circular-extension [28..34]: Circular extension chain involving 'CycleA': CycleA -> CycleB -> CycleA"#
  );
}

// extending a builtin type emits an UnresolvedExtends diagnostic
#[test]
fn extends_with_builtin_parent_should_emit_unresolved_diagnostic() {
  // _extends: string is not a user-defined schema so it should fail
  let (db, project, file) = load_local_vault(file!(), "extends_vault", "_types/ExtendsBuiltin.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema ExtendsBuiltin
  parent: Object
  fields:
    x: string
diagnostics:
  unresolved-extends [28..34]: Cannot resolve extended schema ' string'"#
  );
}

// overriding an inherited field with a wider type emits a FieldRefinementViolation diagnostic
#[test]
fn extends_with_field_widening_should_emit_refinement_violation() {
  let (db, project, file) = load_local_vault(file!(), "extends_vault", "_types/WidenChild.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema WidenChild
  parent: Parent
  fields:
    name: string
    status: number | string
diagnostics:
  field-refinement-violation [61..83]: Field 'status' redefined with type 'number | string' which is not a subtype of 'string' from parent schema 'Parent'"#
  );
}
