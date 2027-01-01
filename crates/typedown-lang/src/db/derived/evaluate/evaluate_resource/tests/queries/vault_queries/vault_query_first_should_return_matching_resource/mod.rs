use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::types::TdRuntimeObj;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::load_local_vault;
use typedown_types::istr::IStr;

// vault.from_nodes(Person).first() returns a matching resource object
#[test]
fn vault_query_first_should_return_matching_resource() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "vault_query_first.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let result = evaluate_resource(&db, symbol);
  let obj = result
    .value(&db)
    .value
    .as_ref()
    .expect("should produce an object");
  let result_field = obj
    .get_owned_field(&db, IStr::constant_result())
    .expect("should have result field");
  let schema_obj = result_field
    .as_td_schema_obj()
    .expect("first() should produce a schema object");
  let schema_name = schema_obj.value(&db).schema.display_name(&db);
  let mut field_types: Vec<String> = schema_obj
    .all_fields(&db)
    .into_iter()
    .map(|(field_name, field_value)| {
      format!(
        "  {field_name}: {}",
        field_value.get_typ(&db).display_name(&db)
      )
    })
    .collect();
  field_types.sort();
  let diagnostics_str = format_diagnostics(&result.value(&db).diagnostics, None);
  let output = format!(
    "result: {schema_name} {{
{}
}}
{diagnostics_str}",
    field_types.join("\n")
  );
  assert_eq!(
    output,
    r#"result: Person {
  age: number
  employer: Company
  name: string
}
(no diagnostics)"#
  );
}
