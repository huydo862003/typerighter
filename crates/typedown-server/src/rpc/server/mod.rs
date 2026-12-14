#[cfg(test)]
mod tests;

mod handlers;
pub(crate) mod utils;
mod watcher;

use std::path::PathBuf;
use std::sync::Arc;

use lsp_server::{Connection, Message, Request, Response};
use notify::RecommendedWatcher;

use typedown_incremental::{Cancelled, QueryCycle, QueryStorage};
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::parse_schemas::parse_schemas;

use crate::core::analysis_host::AnalysisHost;
use crate::rpc::contract::*;

use utils::request_barrier::RequestBarrier;

/// RPC build server over lsp-server Connection
pub struct RpcServer {
  connection: Connection,
  host: Arc<std::sync::RwLock<AnalysisHost>>,
  request_barrier: RequestBarrier,
  // Held to keep the watcher alive
  _watcher: RecommendedWatcher,
  fs_thread: std::thread::JoinHandle<()>,
}

impl RpcServer {
  pub fn new(connection: Connection, root_dir: PathBuf) -> anyhow::Result<Self> {
    log::debug!("root: {}", root_dir.display());

    /* Initialize analysis host (loads vault files into the db) */
    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };
    log::debug!("initializing analysis host");
    let host = AnalysisHost::new(db, root_dir.clone())?;

    /* Resolve vault root so the watcher only monitors vault files */
    let vault_root = {
      let snapshot = host.snapshot();
      let config = get_vault_config(&snapshot.db, snapshot.project).get();
      config.value(&snapshot.db).root_dir.clone()
    };

    /* Start file watcher and fs event thread */
    let host = Arc::new(std::sync::RwLock::new(host));
    let sender = connection.sender.clone();

    let (fs_tx, fs_rx) = crossbeam_channel::unbounded::<watcher::FsEvent>();
    let watcher_handle = watcher::setup_watcher(&root_dir, &vault_root, fs_tx)?;

    let fs_host = Arc::clone(&host);
    let fs_thread = std::thread::spawn(move || {
      watcher::fs_watcher_loop(fs_host, sender, fs_rx);
    });

    let server = Self {
      connection,
      host,
      request_barrier: RequestBarrier::new(),
      _watcher: watcher_handle,
      fs_thread,
    };
    server.prewarm();
    Ok(server)
  }

  /// Pre-warm shared upstream queries in the background on startup
  fn prewarm(&self) {
    let host = Arc::clone(&self.host);
    self.request_barrier.spawn(move || {
      let analysis = host.read().unwrap().snapshot();
      let _ = parse_schemas(analysis.db.as_ref(), analysis.project).get();
    });
  }

  pub fn shutdown(self) {
    self.request_barrier.wait();
    drop(self._watcher);
    let _ = self.fs_thread.join();
  }

  pub fn run(&self) -> anyhow::Result<()> {
    for message in &self.connection.receiver {
      match message {
        Message::Request(request) => {
          if self.connection.handle_shutdown(&request)? {
            return Ok(());
          }
          self.handle_request(request);
        }
        Message::Notification(_) | Message::Response(_) => {}
      }
    }
    Ok(())
  }

  fn handle_request(&self, req: Request) {
    let host = Arc::clone(&self.host);
    let sender = self.connection.sender.clone();
    let request_id = req.id.clone();
    let method = req.method.clone();

    self.request_barrier.spawn(move || {
      /* Take a read snapshot of the host, then dispatch off the lock */
      let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let analysis = host.read().unwrap().snapshot();
        handlers::dispatch_request(&method, req.params, &analysis)
      }));

      /* Map the outcome to an RPC response, logging unexpected panics */
      let response = match result {
        Ok(Ok(value)) => Response::new_ok(request_id, value),
        Ok(Err(error)) => Response::new_err(request_id, error.code, error.message),
        Err(payload) => {
          if payload.downcast_ref::<Cancelled>().is_some() {
            Response::new_err(
              request_id,
              CANCELLED_ERROR_CODE,
              "Request cancelled: content modified".into(),
            )
          } else {
            let message = payload
              .downcast_ref::<String>()
              .cloned()
              .or_else(|| {
                payload
                  .downcast_ref::<&str>()
                  .map(|string| string.to_string())
              })
              .or_else(|| {
                payload.downcast_ref::<QueryCycle>().map(|cycle| {
                  format!(
                    "query cycle detected (jar_offset={}, entry_index={})",
                    cycle.jar_offset, cycle.entry_index
                  )
                })
              })
              .unwrap_or("(unknown panic payload)".to_string());
            log::error!("[{method}] panic: {message}");
            Response::new_err(
              request_id,
              lsp_server::ErrorCode::InternalError as i32,
              format!("Internal error: {message}"),
            )
          }
        }
      };

      let _ = sender.send(Message::Response(response));
    });
  }
}
