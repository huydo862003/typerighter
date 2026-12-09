use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crossbeam_channel::Sender;
use lsp_server::{Connection, Message, Notification, Request, Response};
use notify::event::{ModifyKind, RenameMode};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use rayon::ThreadPool;
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use ropey::Rope;
use typedown_incremental::{CacheSession, Cancelled, QueryStorage, SerializableQueryDatabase};
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::check_schemas::check_schemas;
use typedown_lang::db::derived::evaluate::evaluate_resource::evaluate_resource;
use typedown_lang::db::derived::evaluate::evaluate_typ::evaluate_typ;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::members::schema_members;
use typedown_lang::db::derived::name_resolver::resolution_index::find_transitive_referrers;
use typedown_lang::db::derived::name_resolver::resolve::resolve;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::db::derived::typechecker::typecheck::typecheck;
use typedown_lang::db::types::{CustomComponentEntry, File, Project, ProjectRedNode, SymbolKind};
use typedown_lang::db::utils::{is_content_file, is_internal_file, is_typ_file};
use typedown_lang::integrations::export::{
  export_component_resources, export_page_resource_html, export_page_resource_nav,
  export_page_resource_summary, export_prop_descriptors, export_ssg_flags, resolve_schema_label,
};
use typedown_lang::integrations::format::format_markdown;
use typedown_lang::integrations::lint::lint_markdown;
use typedown_lang::syntax::ast::{AstNode, SourceFile};
use typedown_lang::syntax::diagnostic::{Severity, TdDiagnostic, TdDiagnosticKind};

use typedown_types::path::normalize_path;

use crate::rpc::link_graph::get_link_graph;

use crate::core::analysis::Analysis;
use crate::core::analysis_host::AnalysisHost;
use crate::core::utils::fs::{
  get_cache_dir, get_component_contract_path, is_asset_file, is_vault_config,
};

use super::contract::*;

#[derive(Debug, PartialEq)]
enum FsEventKind {
  Created,
  Modified,
  Renamed(PathBuf), // carries the destination path
  Removed,
}

struct FsEvent {
  path: PathBuf,
  kind: FsEventKind,
}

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

    let (fs_tx, fs_rx) = crossbeam_channel::unbounded::<FsEvent>();
    let watcher = Self::setup_watcher(&root_dir, &vault_root, fs_tx)?;

    /* Build rayon thread pool for parallel request handling */
    let num_threads = std::thread::available_parallelism()
      .map(|count| count.get())
      .unwrap_or(4);
    let request_thread_pool = rayon::ThreadPoolBuilder::new()
      .num_threads(num_threads)
      .build()?;

    let fs_host = Arc::clone(&host);
    let fs_thread = std::thread::spawn(move || {
      Self::fs_watcher_loop(fs_host, sender, fs_rx);
    });

    Ok(Self {
      connection,
      host,
      request_thread_pool,
      cache_session,
      cache_dir,
      _watcher: watcher,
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
        dispatch_request(&method, req.params, &analysis)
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

  /// Set up the file watcher
  fn setup_watcher(
    root_dir: &Path,
    vault_root: &Path,
    fs_tx: crossbeam_channel::Sender<FsEvent>,
  ) -> anyhow::Result<RecommendedWatcher> {
    let vault_root = vault_root.to_path_buf();
    let contract_path = get_component_contract_path(root_dir);
    let mut watcher = notify::recommended_watcher(move |result: Result<Event, notify::Error>| {
      let Ok(event) = result else { return };

      // Rename with both paths known in a single event
      if let EventKind::Modify(ModifyKind::Name(RenameMode::Both)) = event.kind {
        if let [from, to] = event.paths.as_slice() {
          // Vault config rename: treat as config modified (not a content rename)
          if is_vault_config(from) || is_vault_config(to) {
            let _ = fs_tx.send(FsEvent {
              path: to.clone(),
              kind: FsEventKind::Modified,
            });
            return;
          }

          let from_relevant =
            from.starts_with(&vault_root) && (is_content_file(from) || is_asset_file(from));
          let to_relevant =
            to.starts_with(&vault_root) && (is_content_file(to) || is_asset_file(to));
          if from_relevant && to_relevant {
            let _ = fs_tx.send(FsEvent {
              path: from.clone(),
              kind: FsEventKind::Renamed(to.clone()),
            });
          } else {
            if from_relevant {
              let _ = fs_tx.send(FsEvent {
                path: from.clone(),
                kind: FsEventKind::Removed,
              });
            }
            if to_relevant {
              let _ = fs_tx.send(FsEvent {
                path: to.clone(),
                kind: FsEventKind::Created,
              });
            }
          }
        }
        return;
      }

      // Only watch vault config, component contract, and content/assets inside the vault
      for path in &event.paths {
        if is_vault_config(path) || *path == contract_path {
          // Accept config and contract file changes regardless of location
        } else if path.starts_with(&vault_root)
          && path.is_dir()
          && matches!(event.kind, EventKind::Create(_) | EventKind::Remove(_))
        {
          // Accept vault directory create/remove so new folders are scanned
        } else if path.starts_with(&vault_root) && (is_content_file(path) || is_asset_file(path)) {
          // Accept vault content and asset changes
        } else {
          continue;
        }
        let kind = match event.kind {
          EventKind::Create(_) => FsEventKind::Created,
          EventKind::Modify(ModifyKind::Name(RenameMode::From)) => FsEventKind::Removed,
          EventKind::Modify(ModifyKind::Name(RenameMode::To)) => FsEventKind::Created,
          // macOS emits RenameMode::Any without pairing; infer direction from disk
          EventKind::Modify(ModifyKind::Name(RenameMode::Any)) => {
            if path.exists() {
              FsEventKind::Created
            } else {
              FsEventKind::Removed
            }
          }
          EventKind::Modify(_) => FsEventKind::Modified,
          EventKind::Remove(_) => FsEventKind::Removed,
          _ => continue,
        };
        let _ = fs_tx.send(FsEvent {
          path: path.clone(),
          kind,
        });
      }
    })?;

    watcher.watch(root_dir, RecursiveMode::Recursive)?;
    Ok(watcher)
  }

  fn fs_watcher_loop(
    host: Arc<std::sync::RwLock<AnalysisHost>>,
    sender: Sender<Message>,
    fs_rx: crossbeam_channel::Receiver<FsEvent>,
  ) {
    while let Ok(first) = fs_rx.recv() {
      let mut all_events = vec![first];

      // Drain additional events within 50ms for batching
      let deadline = std::time::Instant::now() + Duration::from_millis(50);
      loop {
        match fs_rx.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now())) {
          Ok(event) => all_events.push(event),
          Err(crossbeam_channel::RecvTimeoutError::Timeout) => break,
          Err(crossbeam_channel::RecvTimeoutError::Disconnected) => return,
        }
      }

      // Collect unique affected paths (including rename destinations)
      let mut affected_paths: HashSet<PathBuf> = HashSet::new();
      for event in &all_events {
        affected_paths.insert(event.path.clone());
        if let FsEventKind::Renamed(to) = &event.kind {
          affected_paths.insert(to.clone());
        }
      }

      // Scan newly created directories for files that inotify may have missed
      for event in &all_events {
        if matches!(event.kind, FsEventKind::Created)
          && event.path.is_dir()
          && let Ok(entries) = std::fs::read_dir(&event.path)
        {
          for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
              affected_paths.insert(path);
            }
          }
        }
      }

      // Snapshot old sidebar metadata before updating the database
      // This lets us compare old/new to determine notification type
      let old_sidebar: HashMap<PathBuf, Option<TdSidebarItem>> = Cancelled::catch(|| {
        let analysis = host.read().unwrap().snapshot();
        let db = &analysis.db;
        let project = analysis.project;
        let config = get_vault_config(db, project);
        let root_dir = config.root_dir(db);
        let files = project.files(db);

        let mut result = HashMap::new();
        for path in &affected_paths {
          if !path.starts_with(&root_dir) || !is_content_file(path) {
            continue;
          }
          let relative = normalize_path(path.strip_prefix(&root_dir).unwrap_or(path));
          if let Some(file) = files.get(path) {
            result.insert(
              path.clone(),
              build_sidebar_item(db, project, *file, &relative),
            );
          }
        }
        result
      })
      .unwrap_or_default();

      // Apply changes to the host
      {
        let mut host_guard = host.write().unwrap();
        for event in &all_events {
          match &event.kind {
            FsEventKind::Created | FsEventKind::Modified => {
              host_guard.on_disk_change(event.path.clone())
            }
            FsEventKind::Removed => host_guard.on_disk_delete(event.path.clone()),
            FsEventKind::Renamed(to) => {
              host_guard.on_did_rename_file(event.path.clone(), to.clone())
            }
          }
        }
      }

      // If a concurrent write cancels these queries, skip and let the next batch retry
      let Ok(()) = Cancelled::catch(|| {
        let analysis = host.read().unwrap().snapshot();
        let db = &analysis.db;
        let project = analysis.project;
        let config = get_vault_config(db, project);
        let root_dir = config.root_dir(db);

        // Notify subscribers if any pending event is a config file change
        if affected_paths.iter().any(|path| is_vault_config(path)) {
          let config = build_site_config(db, project);
          send_notification(&sender, NOTIF_CONFIG_CHANGED, &config);
        }

        // Notify subscribers when the component contract is updated
        if affected_paths.contains(&get_component_contract_path(&project.root_dir(db))) {
          send_notification(&sender, NOTIF_COMPONENT_CONTRACT_CHANGED, &());
        }

        // Emit fine-grained notifications per path
        for path in &affected_paths {
          if !path.starts_with(&root_dir) {
            continue;
          }

          let relative = normalize_path(path.strip_prefix(&root_dir).unwrap_or(path));

          if is_typ_file(path) {
            let Some(name) = path
              .file_stem()
              .and_then(|stem| stem.to_str())
              .map(str::to_string)
            else {
              continue;
            };
            let affected_files = collect_affected_files(db, project, path, &root_dir);
            if path.exists() {
              // Push schema properties so client avoids N getSchema calls
              if let Ok(info) = get_schema(&analysis, &name) {
                send_notification(
                  &sender,
                  NOTIF_SCHEMA_CHANGED,
                  &TdSchemaChangedNotification {
                    schema: name,
                    affected_files,
                    label: info.label,
                    properties: info.properties,
                  },
                );
              }
            } else {
              send_notification(
                &sender,
                NOTIF_SCHEMA_DELETED,
                &TdSchemaDeletedNotification {
                  schema: name,
                  affected_files,
                },
              );
            }
          } else if is_content_file(path) || is_asset_file(path) {
            if !path.exists() {
              send_notification(
                &sender,
                NOTIF_CONTENT_DELETED,
                &TdContentDeletedNotification { filepath: relative },
              );
            } else if !old_sidebar.contains_key(path) {
              // New file: not in old snapshot
              let files = project.files(db);
              let new_sidebar = files
                .get(path)
                .and_then(|file| build_sidebar_item(db, project, *file, &relative));
              let component_resources = files
                .get(path)
                .map(|file| file_component_resources(db, project, *file, &relative))
                .unwrap_or_default();
              send_notification(
                &sender,
                NOTIF_CONTENT_CREATED,
                &TdContentCreatedNotification {
                  filepath: relative,
                  sidebar: new_sidebar,
                  component_resources,
                },
              );
            } else {
              // Existing file modified: compare old/new sidebar metadata
              let affected_files = collect_affected_files(db, project, path, &root_dir);
              let files = project.files(db);
              let new_sidebar = files
                .get(path)
                .and_then(|file| build_sidebar_item(db, project, *file, &relative));
              if has_sidebar_metadata_changed(
                old_sidebar.get(path).and_then(|item| item.as_ref()),
                new_sidebar.as_ref(),
              ) {
                // Frontmatter changed: push new sidebar entry
                let component_resources = files
                  .get(path)
                  .map(|file| file_component_resources(db, project, *file, &relative))
                  .unwrap_or_default();
                send_notification(
                  &sender,
                  NOTIF_CONTENT_METADATA_CHANGED,
                  &TdContentMetadataNotification {
                    filepath: relative,
                    affected_files,
                    sidebar: new_sidebar,
                    component_resources,
                  },
                );
              } else {
                // Body-only change: lightweight notification
                let component_resources = files
                  .get(path)
                  .map(|file| file_component_resources(db, project, *file, &relative))
                  .unwrap_or_default();
                send_notification(
                  &sender,
                  NOTIF_CONTENT_BODY_CHANGED,
                  &TdContentBodyNotification {
                    filepath: relative,
                    affected_files,
                    component_resources,
                  },
                );
              }
            }
          }
        }
      }) else {
        continue;
      };
    }
  }
}

/// Compare sidebar-relevant fields only, ignoring file_metadata (mtime changes on every save)
fn has_sidebar_metadata_changed(
  old_item: Option<&TdSidebarItem>,
  new_item: Option<&TdSidebarItem>,
) -> bool {
  match (old_item, new_item) {
    (None, None) => false,
    (Some(_), None) | (None, Some(_)) => true,
    (Some(old), Some(new)) => {
      old.label != new.label
        || old.schema != new.schema
        || old.schema_label != new.schema_label
        || old.icon != new.icon
        || old.excerpt != new.excerpt
        || old.ssg != new.ssg
    }
  }
}

/// Build a sidebar item for a single file, or None if the file has no nav data
fn build_sidebar_item(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  relative: &str,
) -> Option<TdSidebarItem> {
  let nav = export_page_resource_nav(db, project, file)?;
  let schema_label = get_schema_label(db, project, nav.schema.as_deref());
  let flags = export_ssg_flags(db, project, file);
  Some(TdSidebarItem {
    filepath: relative.to_string(),
    schema: nav.schema,
    schema_label,
    label: nav.label,
    icon: nav.icon.map(|icon| TdIcon { name: icon.name }),
    excerpt: nav.excerpt,
    file_metadata: TdFileMetadata {
      mtime_secs: nav.metadata.mtime_secs,
      ctime_secs: nav.metadata.ctime_secs,
    },
    ssg: TdSsgFlags {
      show_in_sidebar: flags.show_in_sidebar,
      show_in_search: flags.show_in_search,
      crawlable: flags.crawlable,
    },
  })
}

fn send_notification<T: serde::Serialize>(sender: &Sender<Message>, method: &str, params: &T) {
  let notification = Notification::new(method.to_string(), serde_json::to_value(params).unwrap());
  let _ = sender.send(Message::Notification(notification));
}

// Extract component resources for a single file, serialized as JSON values
fn file_component_resources(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  relative: &str,
) -> Vec<serde_json::Value> {
  export_component_resources(db, project, file)
    .into_iter()
    .map(|resource| {
      serde_json::json!({
        "type": resource.component_type,
        "filepath": relative,
        "fields": resource.fields,
      })
    })
    .collect()
}

fn parse_params<T: serde::de::DeserializeOwned>(params: serde_json::Value) -> RpcResult<T> {
  serde_json::from_value(params).map_err(|error| RpcError::invalid_params(error.to_string()))
}

fn dispatch_request(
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
      Ok(serde_json::to_value(build_file(analysis, &params.file_path)?).unwrap())
    }
    METHOD_REQUEST_FILES => {
      let params: FilePathsParams = parse_params(params)?;
      Ok(serde_json::to_value(build_files(analysis, &params.file_paths)?).unwrap())
    }
    METHOD_LIST_VAULT => Ok(serde_json::to_value(list_vault(analysis)?).unwrap()),
    METHOD_LIST_FILES_GROUPED_BY_SCHEMA => {
      Ok(serde_json::to_value(list_files_grouped_by_schema(analysis)?).unwrap())
    }
    METHOD_LIST_SIDEBAR => Ok(serde_json::to_value(list_sidebar(analysis)?).unwrap()),
    METHOD_LIST_COMPONENT_RESOURCES => {
      let params: ResourceParams = parse_params(params)?;
      Ok(serde_json::to_value(list_component_resources(analysis, &params.component_type)?).unwrap())
    }
    METHOD_LINK_GRAPH => Ok(serde_json::to_value(get_link_graph(analysis)?).unwrap()),
    METHOD_LIST_SCHEMAS => Ok(serde_json::to_value(list_schemas(analysis)?).unwrap()),
    METHOD_GET_SCHEMA => {
      let params: SchemaParams = parse_params(params)?;
      Ok(serde_json::to_value(get_schema(analysis, &params.schema)?).unwrap())
    }
    METHOD_GET_VERSION => Ok(
      serde_json::to_value(format!(
        "{} (built {})",
        env!("CARGO_PKG_VERSION"),
        env!("BUILD_TIMESTAMP"),
      ))
      .unwrap(),
    ),
    METHOD_GET_CONFIG => Ok(serde_json::to_value(get_config(analysis)?).unwrap()),
    METHOD_CHECK_VAULT => Ok(serde_json::to_value(check_vault(analysis)?).unwrap()),
    METHOD_FORMAT_FILE => {
      let params: FilePathParams = parse_params(params)?;
      Ok(serde_json::to_value(format_file(analysis, &params.file_path)?).unwrap())
    }
    _ => Err(RpcError {
      code: lsp_server::ErrorCode::MethodNotFound as i32,
      message: format!("Method not found: {method}"),
    }),
  }
}

// Collect vault-relative paths of files that transitively reference the given file
fn collect_affected_files(
  db: &TypedownDatabase,
  project: Project,
  changed_path: &Path,
  root_dir: &Path,
) -> Vec<String> {
  let changed_file = match project.files(db).get(changed_path) {
    Some(file) => *file,
    None => return vec![],
  };
  find_transitive_referrers(db, project, changed_file)
    .into_iter()
    .filter_map(|file| {
      let path = file.handle(db).path()?.clone();
      path.strip_prefix(root_dir).ok().map(normalize_path)
    })
    .collect()
}

/* Request implementations */

fn build_file(analysis: &Analysis, file_path: &str) -> RpcResult<TdBuiltResource> {
  let mut results = build_files(analysis, &[file_path.to_string()])?;
  Ok(results.swap_remove(0))
}

fn build_files(analysis: &Analysis, file_paths: &[String]) -> RpcResult<Vec<TdBuiltResource>> {
  let db = &analysis.db;
  let project = analysis.project;

  let config = get_vault_config(db, project);
  let root_dir = config.root_dir(db);
  let files = project.files(db);

  /* Resolve file handles sequentially before the parallel phase */
  let resolved: RpcResult<Vec<(usize, _)>> = file_paths
    .iter()
    .enumerate()
    .map(|(index, entry)| {
      let path = root_dir.join(entry.as_str());
      let file = files
        .get(&path)
        .ok_or_else(|| RpcError::invalid_params(format!("File not found: {entry}")))?;
      Ok((index, *file))
    })
    .collect();
  let resolved = resolved?;

  /* Export and render each file in parallel */
  let results: RpcResult<Vec<TdBuiltResource>> = resolved
    .into_par_iter()
    .map(|(index, file)| {
      let entry = &file_paths[index];
      let exported = export_page_resource_html(db, project, file)
        .ok_or_else(|| RpcError::invalid_params(format!("File is not a resource: {entry}")))?;

      let schema_label = get_schema_label(db, project, exported.schema.as_deref());

      Ok(TdBuiltResource {
        schema: exported.schema,
        schema_label,
        label: exported.label,
        icon: exported.icon.map(|icon| TdIcon { name: icon.name }),
        header: exported.header,
        content: exported.content,
        headings: exported
          .headings
          .into_iter()
          .map(|heading| TdHeading {
            level: heading.level,
            title: heading.title,
            title_html: heading.title_html,
            slug: heading.slug,
          })
          .collect(),
        title: exported.title,
        excerpt: exported.excerpt,
        file_metadata: TdFileMetadata {
          mtime_secs: exported.metadata.mtime_secs,
          ctime_secs: exported.metadata.ctime_secs,
        },
        seo_metadata: exported.seo_metadata.map(|metadata| TdSeoMeta {
          title: metadata.title,
          description: metadata.description,
          image: metadata.image,
          lang: metadata.lang,
        }),
        show_in_sidebar: exported.ssg_flags.show_in_sidebar,
        show_in_search: exported.ssg_flags.show_in_search,
        crawlable: exported.ssg_flags.crawlable,
      })
    })
    .collect();

  results
}

fn list_vault(analysis: &Analysis) -> RpcResult<Vec<String>> {
  let db = &analysis.db;
  let project = analysis.project;

  let config = get_vault_config(db, project);
  let root_dir = config.root_dir(db);
  let files = project.files(db);

  let mut result = Vec::new();
  for path in files.keys() {
    if !path.starts_with(&root_dir) {
      continue;
    }
    if !is_content_file(path) || is_internal_file(path) {
      continue;
    }
    let relative = path.strip_prefix(&root_dir).unwrap_or(path);
    result.push(normalize_path(relative));
  }

  Ok(result)
}

fn list_files_grouped_by_schema(
  analysis: &Analysis,
) -> RpcResult<BTreeMap<String, Vec<TdContentSummary>>> {
  let db = &analysis.db;
  let project = analysis.project;

  let config = get_vault_config(db, project);
  let root_dir = config.root_dir(db);
  let files = project.files(db);

  /* Collect eligible files before the parallel phase */
  let entries: Vec<_> = files
    .iter()
    .filter(|(path, _)| {
      path.starts_with(&root_dir) && is_content_file(path) && !is_internal_file(path)
    })
    .map(|(path, file)| {
      (
        normalize_path(path.strip_prefix(&root_dir).unwrap_or(path)),
        *file,
      )
    })
    .collect();

  /* Export summaries in parallel, then group sequentially */
  let summaries: Vec<_> = entries
    .into_par_iter()
    .filter_map(|(relative, file)| {
      let summary = export_page_resource_summary(db, project, file)?;
      let group_key = summary.schema.clone().unwrap_or_default();
      let schema_label = get_schema_label(db, project, summary.schema.as_deref());
      Some((
        group_key,
        TdContentSummary {
          filepath: relative,
          schema: summary.schema,
          schema_label,
          label: summary.label,
          icon: summary.icon.map(|icon| TdIcon { name: icon.name }),
          header: summary.header,
          excerpt: summary.excerpt,
          file_metadata: TdFileMetadata {
            mtime_secs: summary.metadata.mtime_secs,
            ctime_secs: summary.metadata.ctime_secs,
          },
        },
      ))
    })
    .collect();

  let mut groups: BTreeMap<String, Vec<TdContentSummary>> = BTreeMap::new();
  for (group_key, summary) in summaries {
    groups.entry(group_key).or_default().push(summary);
  }

  Ok(groups)
}

fn list_sidebar(analysis: &Analysis) -> RpcResult<Vec<TdSidebarItem>> {
  let db = &analysis.db;
  let project = analysis.project;

  let config = get_vault_config(db, project);
  let root_dir = config.root_dir(db);
  let files = project.files(db);

  /* Collect eligible files before the parallel phase */
  let entries: Vec<_> = files
    .iter()
    .filter(|(path, _)| {
      path.starts_with(&root_dir) && is_content_file(path) && !is_internal_file(path)
    })
    .map(|(path, file)| {
      let relative = normalize_path(path.strip_prefix(&root_dir).unwrap_or(path));
      (relative, *file)
    })
    .collect();

  /* Build sidebar items in parallel, then apply cascade sequentially */
  let mut items: Vec<TdSidebarItem> = entries
    .into_par_iter()
    .filter_map(|(relative, file)| build_sidebar_item(db, project, file, &relative))
    .collect();

  apply_ssg_cascade(&mut items);

  Ok(items)
}

fn list_component_resources(
  analysis: &Analysis,
  component_type: &str,
) -> RpcResult<Vec<serde_json::Value>> {
  let db = &analysis.db;
  let project = analysis.project;
  let config = get_vault_config(db, project);
  let root_dir = config.root_dir(db);
  let files = project.files(db);

  /* Collect eligible files before the parallel phase */
  let entries: Vec<_> = files
    .iter()
    .filter(|(path, _)| path.starts_with(&root_dir) && is_content_file(path))
    .map(|(path, file)| {
      (
        normalize_path(path.strip_prefix(&root_dir).unwrap_or(path)),
        *file,
      )
    })
    .collect();

  /* Export component resources in parallel */
  let result: Vec<serde_json::Value> = entries
    .into_par_iter()
    .flat_map(|(relative, file)| {
      export_component_resources(db, project, file)
        .into_iter()
        .filter(|resource| resource.component_type == component_type)
        .map(|resource| {
          serde_json::json!({
            "type": resource.component_type,
            "filepath": relative.clone(),
            "fields": resource.fields,
          })
        })
        .collect::<Vec<_>>()
    })
    .collect();

  Ok(result)
}

// Cascade SSG flags from index.td to all files in the same directory and subdirectories
fn apply_ssg_cascade(items: &mut [TdSidebarItem]) {
  // Collect flags set to false on index files
  let mut dir_overrides: HashMap<String, (bool, bool, bool)> = HashMap::new();
  for item in items.iter() {
    let path = Path::new(&item.filepath);
    let stem = path.file_stem().and_then(|stem| stem.to_str());
    if stem != Some("index") {
      continue;
    }
    let dir = path
      .parent()
      .and_then(|parent| parent.to_str())
      .unwrap_or("")
      .to_string();
    dir_overrides.insert(
      dir,
      (
        item.ssg.show_in_sidebar,
        item.ssg.show_in_search,
        item.ssg.crawlable,
      ),
    );
  }

  if dir_overrides.is_empty() {
    return;
  }

  for item in items.iter_mut() {
    let path = Path::new(&item.filepath);
    let mut current = path.parent();
    while let Some(dir) = current {
      let dir_str = dir.to_str().unwrap_or("");
      if let Some(&(sidebar, search, crawlable)) = dir_overrides.get(dir_str) {
        if !sidebar {
          item.ssg.show_in_sidebar = false;
        }
        if !search {
          item.ssg.show_in_search = false;
        }
        if !crawlable {
          item.ssg.crawlable = false;
        }
      }
      if dir_str.is_empty() {
        break;
      }
      current = dir.parent();
    }
  }
}

fn get_config(analysis: &Analysis) -> RpcResult<TdSiteConfig> {
  let db = &analysis.db;
  let project = analysis.project;
  Ok(build_site_config(db, project))
}

fn list_schemas(analysis: &Analysis) -> RpcResult<Vec<String>> {
  let db = &analysis.db;
  let project = analysis.project;

  let config = get_vault_config(db, project);
  let root_dir = config.root_dir(db);
  let files = project.files(db);

  /* Collect .typ files before the parallel phase */
  let entries: Vec<_> = files
    .iter()
    .filter(|(path, _)| path.starts_with(&*root_dir) && is_typ_file(path))
    .map(|(_, file)| *file)
    .collect();

  /* Resolve schema symbols in parallel */
  let mut schemas: Vec<String> = entries
    .into_par_iter()
    .filter_map(|file| {
      let symbol = file_symbol(db, project, file).value(db)?;
      matches!(symbol.kind(db), SymbolKind::UserDefinedSchema(..))
        .then(|| symbol.name(db).to_string())
    })
    .collect();

  schemas.sort_unstable();
  Ok(schemas)
}

fn get_schema(analysis: &Analysis, schema: &str) -> RpcResult<TdSchemaInfo> {
  let db = &analysis.db;
  let project = analysis.project;

  let schema_members = schema_members(db, project);
  let symbol = schema_members
    .members(db)
    .get(schema)
    .copied()
    .ok_or_else(|| RpcError::invalid_params("Schema not found"))?;
  let SymbolKind::UserDefinedSchema(_, file) = symbol.kind(db) else {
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

fn get_schema_label(
  db: &TypedownDatabase,
  project: Project,
  schema: Option<&str>,
) -> Option<String> {
  let name = schema?;
  let members = schema_members(db, project);
  let symbol = members.members(db).get(name).copied()?;
  if let SymbolKind::UserDefinedSchema(_, file) = symbol.kind(db) {
    Some(resolve_schema_label(db, project, file))
  } else {
    None
  }
}

// Build a TdSiteConfig from the current project state
fn build_site_config(db: &TypedownDatabase, project: Project) -> TdSiteConfig {
  let config = get_vault_config(db, project);
  let root = project.root_dir(db);
  let root_dir = config.root_dir(db);
  let base_path = config.base_path(db);

  let root_dir_rel = normalize_path(root_dir.strip_prefix(&*root).unwrap_or(&root_dir));

  TdSiteConfig {
    version: config.version(db).to_string(),
    base_path: base_path.to_string(),
    origin: config.origin(db).clone(),
    lang: config.lang(db).to_string(),
    root_dir: root_dir_rel,
    site_title: config.site_title(db).to_string(),
    site_description: config.site_description(db).to_string(),
    repo: config.repo_url(db).as_ref().map(|url| TdRepoConfig {
      url: url.clone(),
      root: config.repo_root(db).clone().unwrap_or_default(),
    }),
    author: config.author(db).clone(),
    license: config.license(db).clone(),
    public_dir: config.public_dir(db).to_string(),
    nav: config
      .nav_items(db)
      .iter()
      .map(|(title, link, icon)| TdNavItem {
        title: title.clone(),
        link: link.clone(),
        icon: icon.clone(),
      })
      .collect(),
    components: config
      .component_entries(db)
      .iter()
      .map(|declaration| match declaration {
        CustomComponentEntry::Dir { path } => TdComponentEntry::Dir { path: path.clone() },
        CustomComponentEntry::Explicit { name, source } => TdComponentEntry::Explicit {
          name: name.clone(),
          source: source.clone(),
        },
      })
      .collect(),
    layout: config.layout(db).map(|layout| TdCustomLayout {
      component: layout.component,
      slots: layout.slots.into_iter().collect(),
      not_found: layout.not_found,
    }),
  }
}

fn check_vault(analysis: &Analysis) -> RpcResult<TdDiagnosticReport> {
  let db = &analysis.db;
  let project = analysis.project;

  let config = get_vault_config(db, project);
  let root_dir = config.root_dir(db);
  let files = project.files(db);

  /* Collect eligible files with their text ropes before the parallel phase */
  let entries: Vec<_> = files
    .iter()
    .filter(|(path, _)| path.starts_with(&*root_dir) && is_content_file(path) && !is_typ_file(path))
    .filter_map(|(path, &file)| {
      let relative_path = normalize_path(path.strip_prefix(&root_dir).unwrap_or(path));
      let rope = analysis.file_rope(path)?;
      Some((file, relative_path, rope))
    })
    .collect();

  let file_count = entries.len() as u32;

  /* Diagnose all content files in parallel */
  let per_file: Vec<Vec<TdDiagnosticItem>> = entries
    .into_par_iter()
    .map(|(file, relative_path, rope)| {
      collect_file_diagnostics(db, project, file, &relative_path, &rope)
    })
    .collect();

  let mut all_diagnostics: Vec<TdDiagnosticItem> = per_file.into_iter().flatten().collect();

  // Check for duplicate schema files
  let schema_check = check_schemas(db, project);
  for schema_diagnostic in schema_check.diagnostics(db) {
    let filepath = if let TdDiagnostic {
      kind: TdDiagnosticKind::DuplicateSchemaName { ref path, .. },
      ..
    } = schema_diagnostic
    {
      path.clone()
    } else {
      String::new()
    };
    all_diagnostics.push(TdDiagnosticItem {
      filepath,
      line: 0,
      column: 0,
      severity: "error".to_string(),
      code: schema_diagnostic.code_str().to_string(),
      message: schema_diagnostic.message(),
    });
  }

  let error_count = all_diagnostics
    .iter()
    .filter(|item| item.severity == "error")
    .count() as u32;
  let warning_count = all_diagnostics
    .iter()
    .filter(|item| item.severity == "warning")
    .count() as u32;

  Ok(TdDiagnosticReport {
    diagnostics: all_diagnostics,
    file_count,
    error_count,
    warning_count,
  })
}

fn format_file(analysis: &Analysis, file_path: &str) -> RpcResult<TdFormatResult> {
  let db = &analysis.db;
  let project = analysis.project;

  let config = get_vault_config(db, project);
  let root_dir = config.root_dir(db);
  let path = root_dir.join(file_path);

  let file = *project
    .files(db)
    .get(&path)
    .ok_or_else(|| RpcError::invalid_params(format!("File not found: {file_path}")))?;

  let root = parse_file(db, project, file).ast(db).node.clone();
  let source_file = SourceFile::cast(root.clone())
    .ok_or_else(|| RpcError::invalid_params("Failed to parse file"))?;

  let original = root.text();
  let formatted = match source_file.body() {
    Some(body) => {
      let frontmatter = original[..body.syntax().start_offset()].to_string();
      let body_formatted = format_markdown(&body);
      // Add blank line between frontmatter and body, empty body or no frontmatter gets no separator
      let separator = if !frontmatter.is_empty() && !body_formatted.is_empty() {
        "\n"
      } else {
        ""
      };
      frontmatter + separator + &body_formatted
    }
    None => original.to_string(),
  };

  let changed = formatted != original;
  Ok(TdFormatResult {
    content: formatted,
    changed,
  })
}

/// Collect all diagnostics for a single content file
fn collect_file_diagnostics(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  filepath: &str,
  rope: &Rope,
) -> Vec<TdDiagnosticItem> {
  let mut items = Vec::new();

  // Parse errors
  let parse_result = parse_file(db, project, file);
  let mut typedown_diagnostics: Vec<TdDiagnostic> = parse_result.diagnostics(db).to_vec();

  // Typecheck and name resolution errors
  let root = parse_result.ast(db).node.clone();
  let project_node = ProjectRedNode::new(project, file, root);
  let typecheck_result = typecheck(db, project_node.clone());
  typedown_diagnostics.extend(typecheck_result.diagnostics(db).iter().cloned());
  let resolve_result = resolve(db, project_node);
  typedown_diagnostics.extend(resolve_result.diagnostics(db).iter().cloned());

  // Evaluation errors
  if let Some(symbol) = file_symbol(db, project, file).value(db) {
    if symbol.kind(db).is_schema() {
      let evaluate_result = evaluate_typ(db, symbol);
      typedown_diagnostics.extend(evaluate_result.diagnostics(db).iter().cloned());
    } else {
      let evaluate_result = evaluate_resource(db, symbol);
      typedown_diagnostics.extend(evaluate_result.diagnostics(db).iter().cloned());
    }
  }

  // Deduplicate diagnostics by (code, line, column)
  let mut seen = std::collections::HashSet::new();
  for diagnostic in &typedown_diagnostics {
    let (start, _) = diagnostic.offsets();
    let start = start.min(rope.len_bytes());
    let char_offset = rope.byte_to_char(start);
    let line = rope.char_to_line(char_offset);
    let column = char_offset - rope.line_to_char(line);
    let (line, column) = (line as u32 + 1, column as u32 + 1);

    let code = diagnostic.code_str().to_string();
    let key = (code.clone(), line, column);
    if !seen.insert(key) {
      continue;
    }

    let severity = match diagnostic.severity {
      Severity::Error => "error",
      Severity::Warning => "warning",
    };
    items.push(TdDiagnosticItem {
      filepath: filepath.to_string(),
      line,
      column,
      severity: severity.to_string(),
      code,
      message: diagnostic.message(),
    });
  }

  // Lint warnings
  let root = parse_result.ast(db).node.clone();
  if let Some(body) = SourceFile::cast(root.clone()).and_then(|source_file| source_file.body()) {
    for diagnostic in lint_markdown(&body) {
      items.push(convert_lint_diagnostic(&diagnostic, filepath, rope));
    }
  }

  items
}

fn convert_lint_diagnostic(lint: &TdDiagnostic, filepath: &str, rope: &Rope) -> TdDiagnosticItem {
  let (start, _) = lint.offsets();
  let start = start.min(rope.len_bytes());
  let char_offset = rope.byte_to_char(start);
  let line = rope.char_to_line(char_offset);
  let column = char_offset - rope.line_to_char(line);
  TdDiagnosticItem {
    filepath: filepath.to_string(),
    line: line as u32 + 1,
    column: column as u32 + 1,
    severity: "warning".to_string(),
    code: lint.code_str().to_string(),
    message: lint.message(),
  }
}

#[cfg(test)]
mod tests {
  use std::sync::{Condvar, Mutex};

  use super::*;
  use crate::core::analysis::Analysis;
  use crate::rpc::contract::{TdFileMetadata, TdSidebarItem, TdSsgFlags};
  use crate::rpc::link_graph::get_link_graph;
  use typedown_lang::db::types::{FileHandle, FileMetadata};

  fn make_item(label: Option<&str>, show_in_search: bool) -> TdSidebarItem {
    TdSidebarItem {
      filepath: "test.td".to_string(),
      schema: None,
      schema_label: None,
      label: label.map(str::to_string),
      icon: None,
      excerpt: None,
      file_metadata: TdFileMetadata {
        mtime_secs: 0,
        ctime_secs: 0,
      },
      ssg: TdSsgFlags {
        show_in_sidebar: true,
        show_in_search,
        crawlable: true,
      },
    }
  }

  #[test]
  fn sidebar_changed_when_show_in_search_differs() {
    let old = make_item(Some("Page"), true);
    let new = make_item(Some("Page"), false);
    assert!(
      has_sidebar_metadata_changed(Some(&old), Some(&new)),
      "should detect show_in_search change"
    );
  }

  #[test]
  fn sidebar_unchanged_when_show_in_search_same() {
    let old = make_item(Some("Page"), true);
    let new = make_item(Some("Page"), true);
    assert!(
      !has_sidebar_metadata_changed(Some(&old), Some(&new)),
      "should not trigger when nothing changed"
    );
  }

  #[test]
  fn link_graph_returns_nodes_and_edges() {
    let root = std::path::PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });

    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };

    let config_content = r#"version: "1"
vault:
  root_dir: "."
"#;
    let schema_content = r#"---
_type: schema
properties:
  ref:
    type: Note
---
"#;
    let note_content = r#"---
_type: Note
---
"#;
    let card_content = r#"---
_type: Card
ref: fref("/note.td")
---
"#;

    let files = HashMap::from([
      (
        root.join("typedown.yaml"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("typedown.yaml"),
            config_content.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        root.join("_types/Note.td"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("_types/Note.td"),
            schema_content.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        root.join("_types/Card.td"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("_types/Card.td"),
            schema_content.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        root.join("note.td"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("note.td"),
            note_content.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        root.join("card.td"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("card.td"),
            card_content.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
    ]);

    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
      Arc::new((Mutex::new(1), Condvar::new())),
    );

    let result = get_link_graph(&analysis)
      .ok()
      .expect("link_graph should succeed");
    let nodes = result["nodes"].as_array().unwrap();
    let edges = result["edges"].as_array().unwrap();

    // Should have content nodes
    assert!(
      nodes
        .iter()
        .any(|node| node["id"].as_str() == Some("note.td")),
      "should have note.td node, got: {nodes:?}"
    );
    assert!(
      nodes
        .iter()
        .any(|node| node["id"].as_str() == Some("card.td")),
      "should have card.td node, got: {nodes:?}"
    );

    // card.td references note.td via fref
    assert!(
      edges.iter().any(|edge| {
        edge["source"].as_str() == Some("card.td") && edge["target"].as_str() == Some("note.td")
      }),
      "should have edge from card.td to note.td, got: {edges:?}"
    );
  }
}
