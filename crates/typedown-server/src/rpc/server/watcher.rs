use rustc_hash::{FxHashMap, FxHashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crossbeam_channel::Sender;
use lsp_server::Message;
use notify::event::{ModifyKind, RenameMode};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use typedown_incremental::Cancelled;
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::resolve::resolve;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::db::derived::typechecker::typecheck::typecheck;
use typedown_lang::db::types::{File, Project};
use typedown_lang::db::utils::{is_content_file, is_typ_file};
use typedown_types::path::normalize_path;

use crate::core::analysis::Analysis;
use crate::core::analysis_host::AnalysisHost;
use crate::core::utils::fs::{get_component_contract_path, is_asset_file, is_vault_config};

use super::utils::build::{
  build_sidebar_item, build_site_config, collect_affected_files, collect_file_component_resources,
};
use super::utils::rpc::send_notification;
use crate::rpc::contract::*;

#[derive(Debug, PartialEq)]
pub(super) enum FsEventKind {
  Created,
  Modified,
  Renamed(PathBuf),
  Removed,
}

pub(super) struct FsEvent {
  pub(super) path: PathBuf,
  pub(super) kind: FsEventKind,
}

pub(super) fn setup_watcher(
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
        let to_relevant = to.starts_with(&vault_root) && (is_content_file(to) || is_asset_file(to));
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

pub(super) fn fs_watcher_loop(
  host: Arc<std::sync::RwLock<AnalysisHost>>,
  sender: Sender<Message>,
  fs_rx: crossbeam_channel::Receiver<FsEvent>,
) {
  while let Ok(first) = fs_rx.recv() {
    let events = batch_events(first, &fs_rx);
    let affected_paths = collect_affected_paths(&events);

    let old_sidebar = snapshot_sidebar(&host, &affected_paths);

    apply_changes(&host, &events);

    // If a concurrent write cancels these queries, skip and let the next batch retry
    let _ = Cancelled::catch(|| {
      emit_notifications(&host, &sender, &affected_paths, &old_sidebar);
    });
  }
}

// Drain additional events within 50ms for batching
fn batch_events(first: FsEvent, rx: &crossbeam_channel::Receiver<FsEvent>) -> Vec<FsEvent> {
  let mut events = vec![first];
  let deadline = std::time::Instant::now() + Duration::from_millis(50);
  loop {
    match rx.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now())) {
      Ok(event) => events.push(event),
      Err(crossbeam_channel::RecvTimeoutError::Timeout) => break,
      Err(crossbeam_channel::RecvTimeoutError::Disconnected) => break,
    }
  }
  events
}

// Collect unique affected paths including rename destinations and new directory contents
fn collect_affected_paths(events: &[FsEvent]) -> FxHashSet<PathBuf> {
  let mut paths = FxHashSet::default();
  for event in events {
    paths.insert(event.path.clone());
    if let FsEventKind::Renamed(to) = &event.kind {
      paths.insert(to.clone());
    }
  }

  // Scan newly created directories for files that inotify may have missed
  for event in events {
    if matches!(event.kind, FsEventKind::Created)
      && event.path.is_dir()
      && let Ok(entries) = std::fs::read_dir(&event.path)
    {
      for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
          paths.insert(path);
        }
      }
    }
  }

  paths
}

// Snapshot old sidebar metadata before updating the database
fn snapshot_sidebar(
  host: &Arc<std::sync::RwLock<AnalysisHost>>,
  affected_paths: &FxHashSet<PathBuf>,
) -> FxHashMap<PathBuf, Option<TdSidebarItem>> {
  Cancelled::catch(|| {
    let analysis = host.read().unwrap().snapshot();
    let db = analysis.db.as_ref();
    let project = analysis.project;
    let config = get_vault_config(db, project);
    let root_dir = &config.value(db).root_dir;
    let files = &project.value(db).files;

    let mut result = FxHashMap::default();
    for path in affected_paths {
      if !path.starts_with(root_dir) || !is_content_file(path) {
        continue;
      }
      let relative = normalize_path(path.strip_prefix(root_dir).unwrap_or(path));
      if let Some(file) = files.get(path) {
        result.insert(
          path.clone(),
          build_sidebar_item(db, project, *file, &relative),
        );
      }
    }
    result
  })
  .unwrap_or_default()
}

fn apply_changes(host: &Arc<std::sync::RwLock<AnalysisHost>>, events: &[FsEvent]) {
  let mut host_guard = host.write().unwrap();
  for event in events {
    match &event.kind {
      FsEventKind::Created | FsEventKind::Modified => host_guard.on_disk_change(event.path.clone()),
      FsEventKind::Removed => host_guard.on_disk_delete(event.path.clone()),
      FsEventKind::Renamed(to) => host_guard.on_did_rename_file(event.path.clone(), to.clone()),
    }
  }
}

fn emit_notifications(
  host: &Arc<std::sync::RwLock<AnalysisHost>>,
  sender: &Sender<Message>,
  affected_paths: &FxHashSet<PathBuf>,
  old_sidebar: &FxHashMap<PathBuf, Option<TdSidebarItem>>,
) {
  let analysis = host.read().unwrap().snapshot();
  let db = analysis.db.as_ref();
  let project = analysis.project;
  let config = get_vault_config(db, project);
  let root_dir = &config.value(db).root_dir;

  if affected_paths.iter().any(|path| is_vault_config(path)) {
    let config = build_site_config(db, project);
    send_notification(sender, NOTIF_CONFIG_CHANGED, &config);
  }

  if affected_paths.contains(&get_component_contract_path(&project.value(db).root_dir)) {
    send_notification(sender, NOTIF_COMPONENT_CONTRACT_CHANGED, &());
  }

  for path in affected_paths {
    if !path.starts_with(root_dir) {
      continue;
    }

    let relative = normalize_path(path.strip_prefix(root_dir).unwrap_or(path));

    if is_typ_file(path) {
      emit_schema_notification(&analysis, sender, path, root_dir, &relative);
    } else if is_content_file(path) || is_asset_file(path) {
      emit_content_notification(&analysis, sender, path, root_dir, &relative, old_sidebar);
    }
  }
}

fn emit_schema_notification(
  analysis: &Analysis,
  sender: &Sender<Message>,
  path: &Path,
  root_dir: &Path,
  _relative: &str,
) {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let Some(name) = path
    .file_stem()
    .and_then(|stem| stem.to_str())
    .map(str::to_string)
  else {
    return;
  };

  if let Some(file) = project.value(db).files.get(path)
    && does_file_have_errors(db, project, *file)
  {
    /* Skip cascading HMR updates while the schema file has errors */
    return;
  }

  let affected_files = collect_affected_files(db, project, path, root_dir);

  if path.exists() {
    if let Ok(info) = super::handlers::get_schema::get_schema(analysis, &name) {
      send_notification(
        sender,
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
      sender,
      NOTIF_SCHEMA_DELETED,
      &TdSchemaDeletedNotification {
        schema: name,
        affected_files,
      },
    );
  }
}

fn emit_content_notification(
  analysis: &Analysis,
  sender: &Sender<Message>,
  path: &Path,
  root_dir: &Path,
  relative: &str,
  old_sidebar: &FxHashMap<PathBuf, Option<TdSidebarItem>>,
) {
  let db = analysis.db.as_ref();
  let project = analysis.project;
  let files = &project.value(db).files;

  if !path.exists() {
    send_notification(
      sender,
      NOTIF_CONTENT_DELETED,
      &TdContentDeletedNotification {
        filepath: relative.to_string(),
      },
    );
    return;
  }

  if !old_sidebar.contains_key(path) {
    // New file: not in old snapshot
    let new_sidebar = files
      .get(path)
      .and_then(|file| build_sidebar_item(db, project, *file, relative));
    let component_resources = files
      .get(path)
      .map(|file| collect_file_component_resources(db, project, *file, relative))
      .unwrap_or_default();
    send_notification(
      sender,
      NOTIF_CONTENT_CREATED,
      &TdContentCreatedNotification {
        filepath: relative.to_string(),
        sidebar: new_sidebar,
        component_resources,
      },
    );
    return;
  }

  // Existing file modified: compare old/new sidebar metadata
  if let Some(file) = files.get(path)
    && does_file_have_errors(db, project, *file)
  {
    /* Skip cascading HMR updates while the content file has errors */
    return;
  }

  let affected_files = collect_affected_files(db, project, path, root_dir);
  let new_sidebar = files
    .get(path)
    .and_then(|file| build_sidebar_item(db, project, *file, relative));

  if has_sidebar_metadata_changed(
    old_sidebar.get(path).and_then(|item| item.as_ref()),
    new_sidebar.as_ref(),
  ) {
    let component_resources = files
      .get(path)
      .map(|file| collect_file_component_resources(db, project, *file, relative))
      .unwrap_or_default();
    send_notification(
      sender,
      NOTIF_CONTENT_METADATA_CHANGED,
      &TdContentMetadataNotification {
        filepath: relative.to_string(),
        affected_files,
        sidebar: new_sidebar,
        component_resources,
      },
    );
  } else {
    let component_resources = files
      .get(path)
      .map(|file| collect_file_component_resources(db, project, *file, relative))
      .unwrap_or_default();
    send_notification(
      sender,
      NOTIF_CONTENT_BODY_CHANGED,
      &TdContentBodyNotification {
        filepath: relative.to_string(),
        affected_files,
        component_resources,
      },
    );
  }
}

// Compare sidebar-relevant fields only, ignoring file_metadata (mtime changes on every save)
pub(super) fn has_sidebar_metadata_changed(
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

/* Check whether a file has parse, name resolution, or typecheck errors */
fn does_file_have_errors(db: &TypedownDatabase, project: Project, file: File) -> bool {
  let parse_result = parse_file(db, project, file);
  if !parse_result.value(db).diagnostics.is_empty() {
    return true;
  }
  let project_node = parse_result.value(db).ast.clone();
  if !resolve(db, project_node.clone())
    .value(db)
    .diagnostics
    .is_empty()
  {
    return true;
  }
  !typecheck(db, project_node).value(db).diagnostics.is_empty()
}
