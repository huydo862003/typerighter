#[cfg(test)]
mod tests;

mod handlers;
mod utils;
mod watcher;

use std::path::PathBuf;
use std::sync::Arc;

use lsp_server::{Connection, Message, Request, Response};
use notify::RecommendedWatcher;
use rayon::ThreadPool;

use typedown_incremental::{CacheSession, Cancelled, QueryStorage, SerializableQueryDatabase};
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::get_vault_config::get_vault_config;

use crate::core::analysis_host::AnalysisHost;
use crate::core::utils::fs::get_cache_dir;
use crate::rpc::contract::*;

/// RPC build server over lsp-server Connection
pub struct RpcServer {
  connection: Connection,
  host: Arc<std::sync::RwLock<AnalysisHost>>,
  request_thread_pool: ThreadPool,
  cache_session: CacheSession,
  cache_dir: PathBuf,
  // Held to keep the watcher alive
  _watcher: RecommendedWatcher,
  fs_thread: std::thread::JoinHandle<()>,
}

impl RpcServer {
  pub fn new(connection: Connection, root_dir: PathBuf) -> anyhow::Result<Self> {
    let cache_dir = get_cache_dir(&root_dir);
    log::debug!("root: {}", root_dir.display());

    /* Open incremental cache from previous session */
    let fresh =
      std::env::var("TYPEDOWN_NO_CACHE").is_ok_and(|value| value == "1" || value == "true");
    let (cache_session, serialized) = if fresh {
      (CacheSession::empty(), None)
    } else {
      log::debug!("loading incremental cache");
      CacheSession::open(&cache_dir).unwrap_or_else(|_| (CacheSession::empty(), None))
    };

    /* Restore query storage from cache, or start fresh */
    let storage = match serialized {
      Some(data) => {
        log::debug!("restoring query storage from cache");
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
          let arc = QueryStorage::from_serialized(data);
          std::sync::Arc::try_unwrap(arc).unwrap_or_else(|arc| (*arc).clone())
        })) {
          Ok(storage) => storage,
          Err(_) => {
            log::warn!("cache deserialization panicked, clearing stale cache");
            let _ = std::fs::remove_dir_all(&cache_dir);
            QueryStorage::default()
          }
        }
      }
      None => QueryStorage::default(),
    };

    /* Initialize analysis host (loads vault files into the db) */
    let db = TypedownDatabase { storage };
    log::debug!("initializing analysis host");
    let host = AnalysisHost::new(db, root_dir.clone())?;

    /* Resolve vault root so the watcher only monitors vault files */
    let vault_root = {
      let snapshot = host.snapshot();
      let config = get_vault_config(&snapshot.db, snapshot.project);
      config.root_dir(&snapshot.db)
    };

    /* Start file watcher and fs event thread */
    let host = Arc::new(std::sync::RwLock::new(host));
    let sender = connection.sender.clone();

    let (fs_tx, fs_rx) = crossbeam_channel::unbounded::<watcher::FsEvent>();
    let watcher_handle = watcher::setup_watcher(&root_dir, &vault_root, fs_tx)?;

    /* Build rayon thread pool for parallel request handling */
    let num_threads = std::thread::available_parallelism()
      .map(|count| count.get())
      .unwrap_or(4);
    let request_thread_pool = rayon::ThreadPoolBuilder::new()
      .num_threads(num_threads)
      .build()?;

    let fs_host = Arc::clone(&host);
    let fs_thread = std::thread::spawn(move || {
      watcher::fs_watcher_loop(fs_host, sender, fs_rx);
    });

    Ok(Self {
      connection,
      host,
      request_thread_pool,
      cache_session,
      cache_dir,
      _watcher: watcher_handle,
      fs_thread,
    })
  }

  pub fn shutdown(self) {
    /* Drain in-flight requests before touching shared state */
    drop(self.request_thread_pool);
    drop(self._watcher);
    let _ = self.fs_thread.join();

    let no_cache =
      std::env::var("TYPEDOWN_NO_CACHE").is_ok_and(|value| value == "1" || value == "true");
    if no_cache {
      log::info!("Skipping cache save (TYPEDOWN_NO_CACHE)");
      return;
    }

    /* Unwrap the host, only possible after thread pool is drained */
    let host = match Arc::try_unwrap(self.host) {
      Err(_) => {
        log::warn!("Skipping cache save: host still referenced");
        return;
      }
      Ok(host) => host,
    };

    /* Serialize the query storage on a background thread with a timeout */
    let db = host
      .into_inner()
      .expect("RwLock should not be poisoned at shutdown")
      .into_db();
    let revision = db
      .storage
      .revision
      .load(std::sync::atomic::Ordering::Acquire) as u64;

    let dump_timeout = std::time::Duration::from_secs(120);
    let (tx, rx) = std::sync::mpsc::channel();
    let dump_thread = std::thread::spawn(move || {
      let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| db.dump()));
      let _ = tx.send(result);
    });

    /* Write the cache file, or clear stale data on failure */
    match rx.recv_timeout(dump_timeout) {
      Ok(Ok(serialized)) => {
        if let Err(error) = self.cache_session.finalize(&serialized, revision) {
          log::error!("Failed to save incremental cache: {error}");
        }
      }
      Ok(Err(_)) => {
        log::error!("Cache dump panicked, clearing stale cache");
        let _ = std::fs::remove_dir_all(&self.cache_dir);
      }
      Err(_) => {
        log::warn!("Cache dump timed out after {dump_timeout:?}, skipping save");
        drop(dump_thread);
      }
    }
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

    self.request_thread_pool.spawn(move || {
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
              .map(|string| string.as_str())
              .or_else(|| payload.downcast_ref::<&str>().copied())
              .unwrap_or("(unknown panic payload)");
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
