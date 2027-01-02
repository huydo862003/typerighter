use std::any::Any;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::rpc::server::utils::request_barrier::RequestBarrier;
use anyhow::Error;
use ropey::Rope;
use typedown_incremental::Cancelled;
use typedown_lang::db::utils::is_typ_file;
use typedown_types::DashMap;

use crate::core::utils::fs::is_vault_config;

use lsp_server::{Connection, Message, Notification, Request, RequestId, Response};
use lsp_types::notification::{
  DidChangeTextDocument, DidChangeWatchedFiles, DidCloseTextDocument, DidOpenTextDocument,
  DidRenameFiles, DidSaveTextDocument, Notification as NotificationTrait,
};
use lsp_types::request::{ExecuteCommand, RegisterCapability, Request as RequestTrait};
use lsp_types::{
  ClientCapabilities, DidChangeTextDocumentParams, DidChangeWatchedFilesParams,
  DidChangeWatchedFilesRegistrationOptions, DidCloseTextDocumentParams, DidOpenTextDocumentParams,
  FileChangeType, FileSystemWatcher, GlobPattern, Registration, RegistrationParams,
  RenameFilesParams, TextDocumentContentChangeEvent, WatchKind,
};

use crate::core::analysis::Analysis;
use crate::core::analysis_host::AnalysisHost;
use crate::core::multiproject::{Multiproject, ProjectEntry};
use crate::core::utils::lsp::{try_extract_path_from_notification, try_extract_path_from_request};
use crate::core::utils::uri::uri_to_path;
use crate::lsp::notification::diagnostics::{
  publish_diagnostics, publish_diagnostics_for_file, send_changed_diagnostics,
};
use crate::lsp::service::commands::backlinks::BacklinksArgs;
use crate::lsp::service::commands::create_linked_resource::{
  self as create_linked, CreateLinkedResourceArgs,
};
use crate::lsp::service::commands::forward_links::ForwardLinksArgs;
use crate::lsp::service::{self, commands};

pub struct Server {
  connection: Connection,
  multiproject: Multiproject,
  client_capabilities: ClientCapabilities,
  request_barrier: RequestBarrier,
  full_diagnostic_generation: Arc<AtomicU64>,
  last_diagnostics_hash: Arc<DashMap<String, u64>>,
}

impl Server {
  pub fn new(
    connection: Connection,
    multiproject: Multiproject,
    client_capabilities: ClientCapabilities,
  ) -> Self {
    Self {
      connection,
      multiproject,
      client_capabilities,
      request_barrier: RequestBarrier::new(),
      full_diagnostic_generation: Arc::new(AtomicU64::new(0)),
      last_diagnostics_hash: Arc::new(DashMap::default()),
    }
  }

  pub fn save(self) {
    self.request_barrier.wait();
    drop(self.multiproject);
  }

  /// Called when a client disconnects but the server should keep running for the next client
  /// Waits for in-flight requests to finish and returns the Multiproject for reuse
  pub fn disconnect(self) -> Multiproject {
    self.request_barrier.wait();
    self.multiproject
  }

  /// Run the server event loop until the client sends a shutdown request
  pub fn run(&self) -> anyhow::Result<()> {
    self.register_file_watcher()?;
    self.register_file_operations()?;

    for message in &self.connection.receiver {
      match message {
        Message::Request(request) => {
          if let Err(error) = self.handle_request(request) {
            log::error!("Failed to handle request: {error}");
          }
        }
        Message::Notification(notification) => {
          if let Err(error) = self.handle_notification(notification) {
            log::error!("Failed to handle notification: {error}");
          }
        }
        Message::Response(_) => {}
      }
    }
    Ok(())
  }

  fn handle_request(&self, request: Request) -> anyhow::Result<()> {
    if self.connection.handle_shutdown(&request)? {
      return Ok(());
    }

    // executeCommand needs the connection for sending applyEdit/showDocument back
    if request.method == ExecuteCommand::METHOD {
      return self.handle_execute_command(request);
    }

    // Resolve to the owning project
    let uri = try_extract_path_from_request(&request)?;
    let path = uri_to_path(&uri).ok_or_else(|| Error::msg("Failed to convert URI to path"))?;
    let project_entry = self.multiproject.load_nearest_project(&path)?;

    let analysis = project_entry
      .host
      .read()
      .map_err(|_| Error::msg("project_entry.host RwLock is poisoned"))?
      .snapshot();

    // Dispatch to thread pool so the main loop stays responsive
    // Cancelled::catch handles didChange cancellation, and the outer catch_unwind
    // guards against unexpected panics so the thread pool thread survives and
    // the client always receives a response
    let method = request.method.clone();
    let sender = self.connection.sender.clone();
    let request_id = request.id.clone();
    self.request_barrier.spawn(move || {
      let resp = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Cancelled::catch(|| service::dispatch(&analysis, request))
      })) {
        Ok(Ok(response)) => response,
        Ok(Err(_)) => Response::new_err(
          request_id,
          lsp_server::ErrorCode::ContentModified as i32,
          "request cancelled: content modified".to_string(),
        ),
        Err(payload) => {
          let message = panic_message(&payload);
          log::error!("{method} panicked: {message}");
          Response::new_err(
            request_id,
            lsp_server::ErrorCode::InternalError as i32,
            format!("internal error: {message}"),
          )
        }
      };
      if let Err(error) = sender.send(Message::Response(resp)) {
        log::error!("Failed to send response: {error}");
      }
    });

    Ok(())
  }

  fn handle_execute_command(&self, req: Request) -> anyhow::Result<()> {
    let params: lsp_types::ExecuteCommandParams = serde_json::from_value(req.params)?;

    match params.command.as_str() {
      commands::CREATE_LINKED_RESOURCE => {
        let args: CreateLinkedResourceArgs = serde_json::from_value(
          params
            .arguments
            .into_iter()
            .next()
            .ok_or_else(|| Error::msg("missing arguments"))?,
        )?;

        // Resolve the project from the source URI
        let source_uri: lsp_types::Uri = args
          .source_uri
          .parse()
          .map_err(|_| Error::msg("invalid source URI"))?;
        let path =
          uri_to_path(&source_uri).ok_or_else(|| Error::msg("Failed to convert URI to path"))?;
        let project_entry = self.multiproject.load_nearest_project(&path)?;
        let analysis = project_entry
          .host
          .read()
          .map_err(|_| Error::msg("RwLock poisoned"))?
          .snapshot();

        if let Err(error) = create_linked::execute(&analysis, args, &self.connection) {
          log::error!("createLinkedResource failed: {error}");
        }

        // Send success response
        self
          .connection
          .sender
          .send(Message::Response(Response::new_ok(req.id, ())))?;
      }
      commands::BACKLINKS => {
        let args: BacklinksArgs = serde_json::from_value(
          params
            .arguments
            .into_iter()
            .next()
            .ok_or_else(|| Error::msg("missing arguments"))?,
        )?;

        let target_uri: lsp_types::Uri = args.uri.parse().map_err(|_| Error::msg("invalid URI"))?;
        let path =
          uri_to_path(&target_uri).ok_or_else(|| Error::msg("Failed to convert URI to path"))?;
        let project_entry = self.multiproject.load_nearest_project(&path)?;
        let analysis = project_entry
          .host
          .read()
          .map_err(|_| Error::msg("RwLock poisoned"))?
          .snapshot();

        let locations = commands::backlinks::execute(&analysis, args);
        self
          .connection
          .sender
          .send(Message::Response(Response::new_ok(req.id, locations)))?;
      }
      commands::FORWARD_LINKS => {
        let args: ForwardLinksArgs = serde_json::from_value(
          params
            .arguments
            .into_iter()
            .next()
            .ok_or_else(|| Error::msg("missing arguments"))?,
        )?;

        let target_uri: lsp_types::Uri = args.uri.parse().map_err(|_| Error::msg("invalid URI"))?;
        let path =
          uri_to_path(&target_uri).ok_or_else(|| Error::msg("Failed to convert URI to path"))?;
        let project_entry = self.multiproject.load_nearest_project(&path)?;
        let analysis = project_entry
          .host
          .read()
          .map_err(|_| Error::msg("RwLock poisoned"))?
          .snapshot();

        let locations = commands::forward_links::execute(&analysis, args);
        self
          .connection
          .sender
          .send(Message::Response(Response::new_ok(req.id, locations)))?;
      }
      _ => {
        self
          .connection
          .sender
          .send(Message::Response(Response::new_err(
            req.id,
            lsp_server::ErrorCode::InvalidParams as i32,
            format!("unknown command: {}", params.command),
          )))?;
      }
    }

    Ok(())
  }

  fn handle_notification(&self, notification: Notification) -> anyhow::Result<()> {
    // DidChangeWatchedFiles can contain changes spanning multiple projects
    // Route each change to its own project independently
    if notification.method == DidChangeWatchedFiles::METHOD {
      let params =
        serde_json::from_value::<DidChangeWatchedFilesParams>(notification.params.clone())?;
      // Collect affected projects so we push diagnostics once per project, not per file
      let mut affected_projects = Vec::new();
      for change in params.changes {
        let Some(path) = uri_to_path(&change.uri) else {
          log::warn!(
            "Could not convert watched file URI to path: {}",
            change.uri.as_str()
          );
          continue;
        };
        // Note: only schema, config, create, or delete events can affect other files in the vault
        // Plain content edits are already checked via single-file diagnostics on didOpen/didChange
        let needs_full_diagnostics = is_typ_file(&path)
          || is_vault_config(&path)
          || matches!(
            change.typ,
            FileChangeType::CREATED | FileChangeType::DELETED
          );
        let project_entry = match self.multiproject.load_nearest_project(&path) {
          Ok(entry) => entry,
          Err(error) => {
            log::warn!(
              "No project found for watched file {}: {error}",
              path.display()
            );
            continue;
          }
        };
        {
          let mut host = project_entry
            .host
            .write()
            .expect("RwLock should not be poisoned");
          match change.typ {
            FileChangeType::CREATED | FileChangeType::CHANGED => {
              host.on_disk_change(path);
            }
            FileChangeType::DELETED => {
              host.on_disk_delete(path);
            }
            _ => {}
          }
        }
        if needs_full_diagnostics
          && !affected_projects
            .iter()
            .any(|project: &Arc<ProjectEntry>| project.root_dir == project_entry.root_dir)
        {
          affected_projects.push(project_entry);
        }
      }
      // Step 3: schedule debounced full diagnostics once per affected project
      for project_entry in &affected_projects {
        let analysis = project_entry
          .host
          .read()
          .expect("RwLock should not be poisoned")
          .snapshot();
        self.schedule_full_diagnostics(analysis);
      }
      return Ok(());
    }

    // workspace/didRenameFiles: update the project state for each renamed file
    if notification.method == DidRenameFiles::METHOD {
      let params = serde_json::from_value::<RenameFilesParams>(notification.params.clone())?;
      let mut affected_projects = Vec::new();
      for file_rename in &params.files {
        let old_uri: lsp_types::Uri = match file_rename.old_uri.parse() {
          Ok(uri) => uri,
          Err(_) => continue,
        };
        let new_uri: lsp_types::Uri = match file_rename.new_uri.parse() {
          Ok(uri) => uri,
          Err(_) => continue,
        };
        let (Some(old_path), Some(new_path)) = (uri_to_path(&old_uri), uri_to_path(&new_uri))
        else {
          continue;
        };
        let project_entry = match self.multiproject.load_nearest_project(&old_path) {
          Ok(entry) => entry,
          Err(_) => continue,
        };
        project_entry
          .host
          .write()
          .expect("RwLock should not be poisoned")
          .on_did_rename_file(old_path, new_path);
        if !affected_projects
          .iter()
          .any(|project: &Arc<ProjectEntry>| project.root_dir == project_entry.root_dir)
        {
          affected_projects.push(project_entry);
        }
      }
      for project_entry in &affected_projects {
        self.send_diagnostics_async(project_entry, None);
      }
      return Ok(());
    }

    // For other notifications, extract the document URI and route to a single project
    // Notifications without a textDocument URI (initialized, $/setTrace, etc) are ignored
    let uri = match try_extract_path_from_notification(&notification) {
      Ok(uri) => uri,
      Err(_) => return Ok(()),
    };
    let path = uri_to_path(&uri).ok_or_else(|| Error::msg("Failed to convert URI to path"))?;

    if notification.method == DidSaveTextDocument::METHOD
      && !is_typ_file(&path)
      && !is_vault_config(&path)
    {
      return Ok(());
    }

    let project_entry = self.multiproject.load_nearest_project(&path)?;

    let method = notification.method.clone();

    // Note: didSave does not mutate host state, so it only needs a read lock for a snapshot
    if method == DidSaveTextDocument::METHOD {
      let analysis = project_entry
        .host
        .read()
        .expect("RwLock should not be poisoned")
        .snapshot();
      self.schedule_full_diagnostics(analysis);
      return Ok(());
    }

    // Step 1: parse notification params before acquiring the host write lock
    let action = parse_text_notification(&notification)?;

    // Step 2: apply the parsed mutation under the write lock and grab a fresh snapshot
    let analysis = {
      let mut host = project_entry
        .host
        .write()
        .expect("RwLock should not be poisoned");
      apply_text_notification(&mut host, action);
      host.snapshot()
    };

    if method == DidOpenTextDocument::METHOD {
      // didOpen: Only check the opened file for fast startup on big vaults
      self.send_diagnostics_with_snapshot(analysis, Some(path));
    } else if method == DidChangeTextDocument::METHOD {
      // didChange: Only re-check the edited file for instant feedback
      self.send_diagnostics_with_snapshot(analysis, Some(path));
    }
    // didClose: No diagnostics needed

    Ok(())
  }

  // Debounce full project diagnostics so autosave bursts only run the latest snapshot
  // Note: sleep on a dedicated short-lived thread so we never block a shared rayon worker thread
  fn schedule_full_diagnostics(&self, analysis: Analysis) {
    // Step 1: bump generation to supersede any pending debounce timers
    let generation = self
      .full_diagnostic_generation
      .fetch_add(1, Ordering::Relaxed)
      + 1;
    let generation_ref = Arc::clone(&self.full_diagnostic_generation);
    let last_hashes = Arc::clone(&self.last_diagnostics_hash);
    let sender = self.connection.sender.clone();
    let barrier = self.request_barrier.clone();

    let _ = std::thread::Builder::new()
      .name("lsp-diagnostic-debounce".to_string())
      .spawn(move || {
        // Step 2: wait out the debounce window before claiming a worker thread
        std::thread::sleep(Duration::from_millis(250));

        if generation_ref.load(Ordering::Relaxed) != generation {
          return;
        }

        // Step 3: dispatch the full pass onto the worker pool if still latest
        barrier.spawn(move || {
          if generation_ref.load(Ordering::Relaxed) != generation {
            return;
          }

          let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            Cancelled::catch(|| publish_diagnostics(&analysis))
          }));

          let notifications = match result {
            Ok(Ok(notification)) => notification,
            Ok(Err(_)) => return,
            Err(payload) => {
              log::error!("diagnostics panicked: {}", panic_message(&payload));
              return;
            }
          };

          // Step 4: send only notifications whose diagnostic hash changed
          send_changed_diagnostics(&sender, &last_hashes, notifications);
        });
      });
  }

  // Compute and send diagnostics on a worker thread using an existing snapshot
  fn send_diagnostics_with_snapshot(&self, analysis: Analysis, path: Option<PathBuf>) {
    let last_hashes = Arc::clone(&self.last_diagnostics_hash);
    let sender = self.connection.sender.clone();
    self.request_barrier.spawn(move || {
      // Silently drop if cancelled by a newer didChange
      // Outer catch_unwind logs unexpected panics instead of losing them in the thread pool
      let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Cancelled::catch(|| match path.as_deref() {
          Some(path) => publish_diagnostics_for_file(&analysis, path),
          None => publish_diagnostics(&analysis),
        })
      }));
      let notifications = match result {
        Ok(Ok(notification)) => notification,
        Ok(Err(_)) => return,
        Err(payload) => {
          log::error!("diagnostics panicked: {}", panic_message(&payload));
          return;
        }
      };
      send_changed_diagnostics(&sender, &last_hashes, notifications);
    });
  }

  // Take a fresh snapshot and send diagnostics on a worker thread
  fn send_diagnostics_async(&self, project_entry: &ProjectEntry, path: Option<&Path>) {
    let analysis = project_entry
      .host
      .read()
      .expect("RwLock should not be poisoned")
      .snapshot();
    let path = path.map(Path::to_path_buf);
    self.send_diagnostics_with_snapshot(analysis, path);
  }

  /* File watcher */
  fn register_file_watcher(&self) -> anyhow::Result<()> {
    let supports_dynamic = self
      .client_capabilities
      .workspace
      .as_ref()
      .and_then(|workspace| workspace.did_change_watched_files.as_ref())
      .and_then(|cap| cap.dynamic_registration)
      .unwrap_or(false);

    if !supports_dynamic {
      return Ok(());
    }

    // Watch all relevant files
    let watchers = vec![
      FileSystemWatcher {
        glob_pattern: GlobPattern::String("**/*.td".to_string()),
        kind: Some(WatchKind::all()),
      },
      FileSystemWatcher {
        glob_pattern: GlobPattern::String("**/*.md".to_string()),
        kind: Some(WatchKind::all()),
      },
      FileSystemWatcher {
        glob_pattern: GlobPattern::String("**/*.{pdf,svg,png,jpg,jpeg,webp}".to_string()),
        kind: Some(WatchKind::all()),
      },
      FileSystemWatcher {
        glob_pattern: GlobPattern::String("**/typedown.yaml".to_string()),
        kind: Some(WatchKind::all()),
      },
      FileSystemWatcher {
        glob_pattern: GlobPattern::String("**/typedown.yml".to_string()),
        kind: Some(WatchKind::all()),
      },
      FileSystemWatcher {
        glob_pattern: GlobPattern::String("**/.typedown/components.json".to_string()),
        kind: Some(WatchKind::all()),
      },
    ];

    let registration = Registration {
      id: "typedown-file-watcher".to_string(),
      method: DidChangeWatchedFiles::METHOD.to_string(),
      register_options: Some(serde_json::to_value(
        DidChangeWatchedFilesRegistrationOptions { watchers },
      )?),
    };

    let request = Request::new(
      RequestId::from("typedown-register-watcher".to_string()),
      RegisterCapability::METHOD.to_string(),
      RegistrationParams {
        registrations: vec![registration],
      },
    );

    self.connection.sender.send(Message::Request(request))?;
    Ok(())
  }

  /// Dynamically register for workspace/willRenameFiles  because some editors (Vscode) ignore static fileOperations capabilities when dynamicRegistration is true
  fn register_file_operations(&self) -> anyhow::Result<()> {
    let supports_dynamic = self
      .client_capabilities
      .workspace
      .as_ref()
      .and_then(|workspace| workspace.file_operations.as_ref())
      .and_then(|file_operation| file_operation.dynamic_registration)
      .unwrap_or(false);

    if !supports_dynamic {
      return Ok(());
    }

    let file_filter = serde_json::json!({
      "filters": [{
        "pattern": { "glob": "**/*.td" }
      }, {
        "pattern": { "glob": "**/*.md" }
      }]
    });

    let registrations = vec![
      Registration {
        id: "typedown-will-rename".to_string(),
        method: "workspace/willRenameFiles".to_string(),
        register_options: Some(file_filter.clone()),
      },
      Registration {
        id: "typedown-did-rename".to_string(),
        method: "workspace/didRenameFiles".to_string(),
        register_options: Some(file_filter),
      },
    ];

    let request = Request::new(
      RequestId::from("typedown-register-file-ops".to_string()),
      RegisterCapability::METHOD.to_string(),
      RegistrationParams { registrations },
    );

    self.connection.sender.send(Message::Request(request))?;
    Ok(())
  }
}

enum TextNotificationAction {
  Open {
    uri: lsp_types::Uri,
    text: String,
  },
  Change {
    path: PathBuf,
    changes: Vec<TextDocumentContentChangeEvent>,
  },
  Close {
    path: PathBuf,
  },
  None,
}

/// Parse text document notification params without holding the host lock
fn parse_text_notification(note: &Notification) -> anyhow::Result<TextNotificationAction> {
  match note.method.as_str() {
    DidOpenTextDocument::METHOD => {
      let params = serde_json::from_value::<DidOpenTextDocumentParams>(note.params.clone())?;
      Ok(TextNotificationAction::Open {
        uri: params.text_document.uri,
        text: params.text_document.text,
      })
    }
    DidChangeTextDocument::METHOD => {
      let params = serde_json::from_value::<DidChangeTextDocumentParams>(note.params.clone())?;
      let path = uri_to_path(&params.text_document.uri)
        .ok_or_else(|| Error::msg("Failed to convert URI to path"))?;
      Ok(TextNotificationAction::Change {
        path,
        changes: params.content_changes,
      })
    }
    DidCloseTextDocument::METHOD => {
      let params = serde_json::from_value::<DidCloseTextDocumentParams>(note.params.clone())?;
      let path = uri_to_path(&params.text_document.uri)
        .ok_or_else(|| Error::msg("Failed to convert URI to path"))?;
      Ok(TextNotificationAction::Close { path })
    }
    _ => Ok(TextNotificationAction::None),
  }
}

/// Apply a pre-parsed text document notification under the host write lock
fn apply_text_notification(host: &mut AnalysisHost, action: TextNotificationAction) {
  match action {
    // Editor opened a file: take ownership of its content from the editor buffer
    TextNotificationAction::Open { uri, text } => {
      host.on_editor_open_file(&uri, text);
    }
    // Editor sent incremental diffs: apply each change to the in-memory rope
    TextNotificationAction::Change { path, changes } => {
      let mut rope = host.open_file_content(&path).cloned().unwrap_or_default();
      for change in changes {
        rope = apply_content_change(rope, change);
      }
      host.on_editor_change_file(path, rope);
    }
    // Editor closed the file: fall back to the on-disk version
    TextNotificationAction::Close { path } => {
      host.on_close_file(&path);
    }
    TextNotificationAction::None => {}
  }
}

/// Apply a single incremental change to a rope
/// If the change has no range it is a full replacement
pub(crate) fn apply_content_change(mut rope: Rope, change: TextDocumentContentChangeEvent) -> Rope {
  let Some(range) = change.range else {
    return Rope::from(change.text);
  };

  let start = rope.line_to_char(range.start.line as usize) + range.start.character as usize;
  let end = rope.line_to_char(range.end.line as usize) + range.end.character as usize;
  rope.remove(start..end);
  rope.insert(start, &change.text);
  rope
}

// Extract a human-readable message from a panic payload
fn panic_message(payload: &Box<dyn Any + Send>) -> &str {
  payload
    .downcast_ref::<String>()
    .map(|string| string.as_str())
    .or_else(|| payload.downcast_ref::<&str>().copied())
    .unwrap_or("unknown panic")
}
