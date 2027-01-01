use typedown_lang::db::derived::name_resolver::members::schema_members;
use typedown_lang::db::types::SymbolKind;
use typedown_lang::integrations::export::{export_prop_descriptors, resolve_schema_label};

use crate::core::analysis::Analysis;

use crate::rpc::contract::{RpcError, RpcResult, TdSchemaInfo};

pub(in crate::rpc::server) fn get_schema(
  analysis: &Analysis,
  schema: &str,
) -> RpcResult<TdSchemaInfo> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let schema_members = schema_members(db, project);
  let symbol = schema_members
    .value(db)
    .members
    .get(&typedown_types::istr::IStr::new(schema))
    .copied()
    .ok_or_else(|| RpcError::invalid_params("Schema not found"))?;
  let SymbolKind::UserDefinedSchema(_, file) = symbol.value(db).kind.clone() else {
    return Err(RpcError::invalid_params("Schema not found"));
  };

  let label = resolve_schema_label(db, project, file);
  let properties = export_prop_descriptors(db, project, file)
    .unwrap_or_else(|| serde_json::Value::Object(Default::default()));

  Ok(TdSchemaInfo {
    schema: schema.to_string(),
    label,
    properties,
  })
}
