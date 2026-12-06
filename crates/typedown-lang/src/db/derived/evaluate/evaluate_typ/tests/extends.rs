use super::super::validate_subtype;
use crate::db::types::TdStaticTyp;
use crate::db::types::typecheck::is_subtyp_of;
use crate::db::{
  derived::evaluate::evaluate_typ::evaluate_typ, derived::name_resolver::file_symbol::file_symbol,
  fixtures::load_vault_fixture,
};
use crate::syntax::diagnostic::*;

#[test]
fn extends_inherits_parent_fields() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Student.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "{:?}",
    result.diagnostics(&db)
  );
  let typ = result.typ(&db).unwrap();
  let schema = typ.as_td_schema_typ().unwrap();
  let fields = schema.get_fields(&db);
  // Inherited from Person
  assert!(
    fields.contains_key("name"),
    "should inherit name from Person"
  );
  assert!(fields.contains_key("age"), "should inherit age from Person");
  // Own field
  assert!(
    fields.contains_key("student_id"),
    "should have own student_id field"
  );
}

#[test]
fn extends_sets_parent_typ() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Student.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  let typ = result.typ(&db).unwrap();
  let schema = typ.as_td_schema_typ().unwrap();
  let parent = schema.parent_typ(&db);
  assert!(parent.is_some(), "Student should have a parent type");
  let parent_name = parent
    .unwrap()
    .as_td_schema_typ()
    .map(|parent| parent.name(&db));
  assert_eq!(parent_name.as_deref(), Some("Person"));
}

#[test]
fn extends_student_is_subtyp_of_person() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Student.td");
  let person_file = project
    .files(&db)
    .iter()
    .find(|(path, _)| path.ends_with("Person.td"))
    .map(|(_, file)| *file)
    .unwrap();
  let student_symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let person_symbol = file_symbol(&db, project, person_file).value(&db).unwrap();
  let student_typ = evaluate_typ(&db, student_symbol).typ(&db).unwrap();
  let person_typ = evaluate_typ(&db, person_symbol).typ(&db).unwrap();
  assert!(
    is_subtyp_of(&db, &student_typ, &person_typ),
    "Student should be a subtype of Person"
  );
  assert!(
    !is_subtyp_of(&db, &person_typ, &student_typ),
    "Person should not be a subtype of Student"
  );
}

#[test]
fn extends_unresolved_emits_diagnostic() {
  let (db, project, file) = load_vault_fixture("evaluate/extends_vault", "_types/Child.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  let diagnostics = result.diagnostics(&db);
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnresolvedExtends { .. },
        ..
      }
    )),
    "expected UnresolvedExtends diagnostic, got {diagnostics:?}"
  );
}

#[test]
fn extends_circular_emits_diagnostic() {
  let (db, project, file) = load_vault_fixture("evaluate/extends_vault", "_types/CycleA.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  let diagnostics = result.diagnostics(&db);
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::CircularExtension { .. },
        ..
      }
    )),
    "expected CircularExtension diagnostic, got {diagnostics:?}"
  );
}

// Subtype overriding a field with a self-referential type (e.g. PltBook.children: list[PltBook])
// should not cause a query cycle panic
#[test]
fn self_referential_field_override_no_cycle() {
  let (db, project, file) =
    load_vault_fixture("evaluate/computed_self_ref_cycle", "_types/PltBook.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.typ(&db).is_some(),
    "PltBook schema should resolve without cycle panic"
  );
  assert!(
    !result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::CircularExtension { .. },
        ..
      }
    )),
    "should not emit CircularExtension: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn extends_field_widening_emits_diagnostic() {
  let (db, project, file) = load_vault_fixture("evaluate/extends_vault", "_types/WidenChild.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = validate_subtype(&db, symbol);
  let diagnostics = result.diagnostics(&db);
  assert!(
    diagnostics.iter().any(
      |diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::FieldRefinementViolation { field, ..}, .. } if field == "status")
    ),
    "expected FieldRefinementViolation for status, got {diagnostics:?}"
  );
}

#[test]
fn extends_override_default_no_diagnostic() {
  let (db, project, file) = load_vault_fixture("evaluate/extends_vault", "_types/NarrowChild.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "overriding default should not produce diagnostics, got {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn extends_transitive_chain_inherits_all_fields() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/GradStudent.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "{:?}",
    result.diagnostics(&db)
  );
  let fields = result
    .typ(&db)
    .unwrap()
    .as_td_schema_typ()
    .unwrap()
    .get_fields(&db);
  // Inherited transitively from Person via Student
  assert!(fields.contains_key("name"));
  assert!(fields.contains_key("age"));
  // Inherited from Student
  assert!(fields.contains_key("student_id"));
  // Own field
  assert!(fields.contains_key("thesis_topic"));
}

#[test]
fn extends_transitive_nominal_subtyping() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/GradStudent.td");
  let person_file = project
    .files(&db)
    .iter()
    .find(|(path, _)| path.ends_with("Person.td"))
    .map(|(_, field)| *field)
    .unwrap();
  let grad_symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let person_symbol = file_symbol(&db, project, person_file).value(&db).unwrap();
  let grad_typ = evaluate_typ(&db, grad_symbol).typ(&db).unwrap();
  let person_typ = evaluate_typ(&db, person_symbol).typ(&db).unwrap();
  assert!(is_subtyp_of(&db, &grad_typ, &person_typ));
}

#[test]
fn extends_builtin_typ_emits_unresolved_diagnostic() {
  // _extends: string is not a user-defined schema so it should fail
  let (db, project, file) =
    load_vault_fixture("evaluate/extends_vault", "_types/ExtendsBuiltin.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  let diagnostics = result.diagnostics(&db);
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnresolvedExtends { .. },
        ..
      }
    )),
    "expected UnresolvedExtends for builtin _extends, got {diagnostics:?}"
  );
}

#[test]
fn extends_identical_field_typ_no_diagnostic() {
  // Redefining an inherited field with the same type is silently allowed
  let (db, project, file) =
    load_vault_fixture("evaluate/extends_vault", "_types/RedundantChild.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "redundant field redefinition should not produce diagnostics, got {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn extends_no_own_properties_inherits_all() {
  // A schema with _extends but no properties block still inherits all parent fields
  let (db, project, file) = load_vault_fixture("evaluate/extends_vault", "_types/NoPropsChild.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "{:?}",
    result.diagnostics(&db)
  );
  let fields = result
    .typ(&db)
    .unwrap()
    .as_td_schema_typ()
    .unwrap()
    .get_fields(&db);
  assert!(fields.contains_key("name"));
  assert!(fields.contains_key("status"));
}

#[test]
fn extends_literal_narrowing_no_diagnostic() {
  // Narrowing a string field to a string literal is a valid refinement
  let (db, project, file) =
    load_vault_fixture("evaluate/extends_vault", "_types/LitNarrowChild.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "literal narrowing should not produce diagnostics, got {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn extends_field_narrowed_to_subschema_no_diagnostic() {
  // EntityChild narrows its inherited `entity: Base` field to `entity: Extended`
  // Extended _extends Base so this is a valid refinement
  let (db, project, file) = load_vault_fixture("evaluate/extends_vault", "_types/EntityChild.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "narrowing a field to a subschema should not produce diagnostics, got {:?}",
    result.diagnostics(&db)
  );
}
