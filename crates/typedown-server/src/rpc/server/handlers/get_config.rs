use crate::core::analysis::Analysis;
use crate::rpc::server::utils::build::build_site_config;

use crate::rpc::contract::{RpcResult, TdSiteConfig};

pub(in crate::rpc::server) fn get_config(analysis: &Analysis) -> RpcResult<TdSiteConfig> {
  let db = analysis.db.as_ref();
  let project = analysis.project;
  Ok(build_site_config(db, project))
}
