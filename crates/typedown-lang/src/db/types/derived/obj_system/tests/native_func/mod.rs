use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::types::derived::obj_system::base::TdRuntimeObj;
use crate::db::types::{
  File, NativeFuncKind, NodeSetPlan, Project, TdNodeSetObj, TdObjEnum, TdStringObj,
};
use crate::tests::utils::fixture::load_local_vault;

const VAULT: &str = "graph_query_vault";

fn get_file(db: &TypedownDatabase, project: Project, suffix: &str) -> File {
  *project
    .value(db)
    .files
    .clone()
    .iter()
    .find(|(path, _)| path.ends_with(suffix))
    .unwrap_or_else(|| panic!("{suffix} not found in project"))
    .1
}

fn get_schema_obj<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  suffix: &str,
) -> TdObjEnum<'db> {
  let file = get_file(db, project, suffix);
  let symbol = file_symbol(db, project, file)
    .get()
    .value(db)
    .value
    .unwrap();
  TdObjEnum::TdTypObj(
    evaluate_typ(db, symbol)
      .get()
      .value(db)
      .typ
      .clone()
      .unwrap(),
  )
}

fn get_resource_obj<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  suffix: &str,
) -> TdObjEnum<'db> {
  let file = get_file(db, project, suffix);
  let symbol = file_symbol(db, project, file)
    .get()
    .value(db)
    .value
    .unwrap();
  evaluate_resource(db, symbol)
    .get()
    .value(db)
    .value
    .clone()
    .unwrap()
}

fn from_nodes<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  schema: TdObjEnum<'db>,
) -> TdObjEnum<'db> {
  NativeFuncKind::NodeSetFromVault.resolve()(db, project, None, vec![schema]).unwrap()
}

fn count(db: &TypedownDatabase, project: Project, node_set: TdObjEnum) -> usize {
  NativeFuncKind::NodeSetCount.resolve()(db, project, Some(node_set), vec![])
    .unwrap()
    .to_display_string(db)
    .parse()
    .unwrap()
}

fn follow<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  node_set: TdObjEnum<'db>,
  field: &str,
) -> TdObjEnum<'db> {
  let field_arg: TdObjEnum = TdStringObj::new(db, field.to_string()).into();
  NativeFuncKind::NodeSetFollow.resolve()(db, project, Some(node_set), vec![field_arg]).unwrap()
}

fn follow_back<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  node_set: TdObjEnum<'db>,
  source_schema: TdObjEnum<'db>,
  field: &str,
) -> TdObjEnum<'db> {
  let field_arg: TdObjEnum = TdStringObj::new(db, field.to_string()).into();
  NativeFuncKind::NodeSetFollowBack.resolve()(
    db,
    project,
    Some(node_set),
    vec![source_schema, field_arg],
  )
  .unwrap()
}

/* from_nodes queries */

// from_nodes(Person) returns all Person resources in the vault
#[test]
fn from_nodes_should_return_all_persons() {
  let (db, project, _) = load_local_vault(file!(), VAULT, "typedown.yaml");
  let person = get_schema_obj(&db, project, "_types/Person.td");
  assert_eq!(count(&db, project, from_nodes(&db, project, person)), 3);
}

// from_nodes(Company) returns all Company resources in the vault
#[test]
fn from_nodes_should_return_all_companies() {
  let (db, project, _) = load_local_vault(file!(), VAULT, "typedown.yaml");
  let company = get_schema_obj(&db, project, "_types/Company.td");
  assert_eq!(count(&db, project, from_nodes(&db, project, company)), 2);
}

// to_list length must equal the count reported by count
#[test]
fn from_nodes_to_list_length_should_match_count() {
  let (db, project, _) = load_local_vault(file!(), VAULT, "typedown.yaml");
  let person = get_schema_obj(&db, project, "_types/Person.td");
  let node_set = from_nodes(&db, project, person);
  let list =
    NativeFuncKind::NodeSetToList.resolve()(&db, project, Some(node_set.clone()), vec![]).unwrap();
  let list_len = list
    .as_td_list_obj()
    .unwrap()
    .value(&db)
    .items
    .clone()
    .len();
  assert_eq!(list_len, count(&db, project, node_set));
}

// first on a non-empty node set must not be null
#[test]
fn from_nodes_first_should_not_be_null() {
  let (db, project, _) = load_local_vault(file!(), VAULT, "typedown.yaml");
  let person = get_schema_obj(&db, project, "_types/Person.td");
  let node_set = from_nodes(&db, project, person);
  let first = NativeFuncKind::NodeSetFirst.resolve()(&db, project, Some(node_set), vec![]).unwrap();
  assert!(!first.is_td_null_obj());
}

/* contains */

// contains returns true for a node fetched from the same set
#[test]
fn node_set_contains_should_return_true_for_known_node() {
  let (db, project, _) = load_local_vault(file!(), VAULT, "typedown.yaml");
  let person = get_schema_obj(&db, project, "_types/Person.td");
  let alice = get_resource_obj(&db, project, "alice.td");
  let node_set = from_nodes(&db, project, person);
  let result =
    NativeFuncKind::NodeSetContains.resolve()(&db, project, Some(node_set), vec![alice]).unwrap();
  assert_eq!(result.to_display_string(&db), "true");
}

// contains returns false for a node from a different schema's set
#[test]
fn node_set_contains_should_return_false_for_node_of_wrong_schema() {
  let (db, project, _) = load_local_vault(file!(), VAULT, "typedown.yaml");
  let company = get_schema_obj(&db, project, "_types/Company.td");
  let alice = get_resource_obj(&db, project, "alice.td");
  let company_set = from_nodes(&db, project, company);
  let result =
    NativeFuncKind::NodeSetContains.resolve()(&db, project, Some(company_set), vec![alice])
      .unwrap();
  assert_eq!(result.to_display_string(&db), "false");
}

/* follow */

// follow deduplicates when multiple source nodes point to the same target
#[test]
fn follow_should_deduplicate_targets() {
  let (db, project, _) = load_local_vault(file!(), VAULT, "typedown.yaml");
  let person = get_schema_obj(&db, project, "_types/Person.td");
  let persons = from_nodes(&db, project, person);
  let employers = follow(&db, project, persons, "employer");
  // alice and bob both -> acme, carol -> globex: 2 unique targets
  assert_eq!(count(&db, project, employers), 2);
}

// follow on an unknown field yields an empty node set
#[test]
fn follow_should_yield_empty_set_for_unknown_field() {
  let (db, project, _) = load_local_vault(file!(), VAULT, "typedown.yaml");
  let person = get_schema_obj(&db, project, "_types/Person.td");
  let persons = from_nodes(&db, project, person);
  let result = follow(&db, project, persons, "nonexistent");
  assert_eq!(count(&db, project, result), 0);
}

/* follow_back */

// follow_back via employer from all companies returns all persons
#[test]
fn follow_back_should_return_all_referencing_nodes() {
  let (db, project, _) = load_local_vault(file!(), VAULT, "typedown.yaml");
  let person = get_schema_obj(&db, project, "_types/Person.td");
  let company = get_schema_obj(&db, project, "_types/Company.td");
  let companies = from_nodes(&db, project, company);
  let persons = follow_back(&db, project, companies, person, "employer");
  assert_eq!(count(&db, project, persons), 3);
}

// follow then follow_back round-trips to the original set
#[test]
fn follow_then_follow_back_should_round_trip() {
  let (db, project, _) = load_local_vault(file!(), VAULT, "typedown.yaml");
  let person = get_schema_obj(&db, project, "_types/Person.td");
  let persons = from_nodes(&db, project, person.clone());
  let employers = follow(&db, project, persons, "employer");
  let back = follow_back(&db, project, employers, person, "employer");
  assert_eq!(count(&db, project, back), 3);
}

// follow_back from a single company returns only its direct employees
#[test]
fn follow_back_from_single_company_should_return_only_its_employees() {
  let (db, project, _) = load_local_vault(file!(), VAULT, "typedown.yaml");
  let person = get_schema_obj(&db, project, "_types/Person.td");
  let company = get_schema_obj(&db, project, "_types/Company.td");
  let companies = from_nodes(&db, project, company);
  let acme = get_resource_obj(&db, project, "acme.td");
  let acme_in_set =
    NativeFuncKind::NodeSetContains.resolve()(&db, project, Some(companies), vec![acme.clone()])
      .unwrap();
  assert_eq!(acme_in_set.to_display_string(&db), "true");

  let acme_set: TdObjEnum = TdNodeSetObj::new(&db, project, NodeSetPlan::Eager(vec![acme])).into();
  let employees = follow_back(&db, project, acme_set, person, "employer");
  assert_eq!(count(&db, project, employees), 2);
}
