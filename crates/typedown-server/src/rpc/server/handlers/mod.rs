mod benchmark_build_all;
mod build_file;
mod check_vault;
mod format_file;
mod get_config;
pub(in crate::rpc::server) mod get_schema;
mod list_component_resources;
mod list_files_grouped_by_schema;
mod list_schemas;
mod list_sidebar;
mod list_vault;

use crate::core::analysis::Analysis;
use crate::rpc::link_graph::get_link_graph;

use crate::rpc::contract::*;

use super::utils::rpc::parse_params;

pub(super) fn dispatch_request(
  method: &str,
  params: serde_json::Value,
  analysis: &Analysis,
) -> RpcResult<serde_json::Value> {
  #[derive(serde::Deserialize)]
  #[serde(rename_all = "camelCase")]
  struct FilePathParams {
    file_path: String,
  }

  #[derive(serde::Deserialize)]
  #[serde(rename_all = "camelCase")]
  struct FilePathsParams {
    file_paths: Vec<String>,
  }

  #[derive(serde::Deserialize)]
  struct SchemaParams {
    schema: String,
  }

  #[derive(serde::Deserialize)]
  #[serde(rename_all = "camelCase")]
  struct ResourceParams {
    component_type: String,
  }

  match method {
    METHOD_REQUEST_FILE => {
      let params: FilePathParams = parse_params(params)?;
      Ok(serde_json::to_value(build_file::build_file(analysis, &params.file_path)?).unwrap())
    }
    METHOD_REQUEST_FILES => {
      let params: FilePathsParams = parse_params(params)?;
      Ok(serde_json::to_value(build_file::build_files(analysis, &params.file_paths)?).unwrap())
    }
    METHOD_LIST_VAULT => Ok(serde_json::to_value(list_vault::list_vault(analysis)?).unwrap()),
    METHOD_LIST_FILES_GROUPED_BY_SCHEMA => Ok(
      serde_json::to_value(list_files_grouped_by_schema::list_files_grouped_by_schema(
        analysis,
      )?)
      .unwrap(),
    ),
    METHOD_LIST_SIDEBAR => Ok(serde_json::to_value(list_sidebar::list_sidebar(analysis)?).unwrap()),
    METHOD_LIST_COMPONENT_RESOURCES => {
      let params: ResourceParams = parse_params(params)?;
      Ok(
        serde_json::to_value(list_component_resources::list_component_resources(
          analysis,
          &params.component_type,
        )?)
        .unwrap(),
      )
    }
    METHOD_LINK_GRAPH => Ok(serde_json::to_value(get_link_graph(analysis)?).unwrap()),
    METHOD_LIST_SCHEMAS => Ok(serde_json::to_value(list_schemas::list_schemas(analysis)?).unwrap()),
    METHOD_GET_SCHEMA => {
      let params: SchemaParams = parse_params(params)?;
      Ok(serde_json::to_value(get_schema::get_schema(analysis, &params.schema)?).unwrap())
    }
    METHOD_GET_VERSION => Ok(
      serde_json::to_value(format!(
        "{} (built {})",
        env!("CARGO_PKG_VERSION"),
        env!("BUILD_TIMESTAMP"),
      ))
      .unwrap(),
    ),
    METHOD_GET_CONFIG => Ok(serde_json::to_value(get_config::get_config(analysis)?).unwrap()),
    METHOD_CHECK_VAULT => {
      let options: check_vault::CheckVaultOptions = parse_params(params).unwrap_or_default();
      Ok(serde_json::to_value(check_vault::check_vault(analysis, &options)?).unwrap())
    }
    METHOD_FORMAT_FILE => {
      let params: FilePathParams = parse_params(params)?;
      Ok(serde_json::to_value(format_file::format_file(analysis, &params.file_path)?).unwrap())
    }
    METHOD_BENCHMARK_BUILD_ALL => {
      Ok(serde_json::to_value(benchmark_build_all::benchmark_build_all(analysis)?).unwrap())
    }
    _ => Err(RpcError {
      code: lsp_server::ErrorCode::MethodNotFound as i32,
      message: format!("Method not found: {method}"),
    }),
  }
}
