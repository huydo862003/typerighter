use std::{
  fmt::Debug,
  panic::{AssertUnwindSafe, catch_unwind},
  path::{Path, PathBuf},
  sync::{Arc, RwLock, atomic::Ordering, mpsc},
  thread,
  time::Duration,
};

use dashmap::DashMap;
use dashmap::mapref::entry::Entry;
use typedown_incremental::{CacheSession, QueryStorage, SerializableQueryDatabase};
use typedown_lang::db::TypedownDatabase;

use crate::core::{analysis_host::AnalysisHost, utils};

pub struct ProjectEntry {
  pub root_dir: PathBuf,
  pub cache: CacheSession,
  pub host: RwLock<AnalysisHost>,
}

impl Debug for ProjectEntry {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(self.root_dir.to_str().unwrap_or("<unknown path>"))?;
    Ok(())
  }
}

pub struct Multiproject {
  projects: DashMap<PathBuf, Arc<ProjectEntry>>,
}

impl Default for Multiproject {
  fn default() -> Self {
    Multiproject {
      projects: DashMap::new(),
    }
  }
}

impl Drop for Multiproject {
  fn drop(&mut self) {
    if !self.projects.is_empty() {
      log::warn!(
        "Multiproject dropped without calling save(), {} project caches will not be persisted",
        self.projects.len()
      );
    }
  }
}

impl Multiproject {
  pub fn projects(&self) -> impl Iterator<Item = Arc<ProjectEntry>> {
    self.projects.iter().map(|entry| entry.value().clone())
  }

  /// Load or return an existing project for the nearest vault root above `nested_dir`
  pub fn load_nearest_project(&self, nested_dir: &Path) -> anyhow::Result<Arc<ProjectEntry>> {
    let project_dir = find_project_root(nested_dir)?;

    // Use entry API to avoid TOCTOU race between get and insert
    match self.projects.entry(project_dir.clone()) {
      Entry::Occupied(entry) => Ok(entry.get().clone()),
      Entry::Vacant(entry) => {
        let project = load_project(&project_dir)?;
        entry.insert(project.clone());
        Ok(project)
      }
    }
  }

  /// Save all project caches to disk
  /// Must be called on the main thread after the event loop exits
  pub fn save(mut self) {
    let no_cache =
      std::env::var("TYPEDOWN_NO_CACHE").is_ok_and(|value| value == "1" || value == "true");
    if no_cache {
      log::info!("Skipping cache save (TYPEDOWN_NO_CACHE)");
      self.projects.clear();
      return;
    }
    // Take ownership so Drop sees an empty map and does not warn
    let projects = std::mem::take(&mut self.projects);
    for (root_dir, project) in projects.into_iter() {
      let entry = match Arc::try_unwrap(project) {
        Ok(entry) => entry,
        Err(_) => {
          log::error!(
            "Cannot save project {}: still referenced elsewhere",
            root_dir.display()
          );
          continue;
        }
      };

      let ProjectEntry {
        host,
        cache: session,
        ..
      } = entry;

      let db = host
        .into_inner()
        .expect("RwLock should not be poisoned at shutdown")
        .into_db();

      let revision = db.storage.revision.load(Ordering::Acquire) as u64;

      // Dump with timeout and panic catch, matching RPC server behavior
      let dump_timeout = Duration::from_secs(120);
      let (tx, rx) = mpsc::channel();
      let dump_thread = thread::spawn(move || {
        let result = catch_unwind(AssertUnwindSafe(|| db.dump()));
        let _ = tx.send(result);
      });

      match rx.recv_timeout(dump_timeout) {
        Ok(Ok(serialized)) => {
          if let Err(error) = session.finalize(&serialized, revision) {
            log::error!(
              "Failed to save incremental cache for {}: {error}",
              root_dir.display()
            );
          }
        }
        Ok(Err(_)) => {
          log::error!(
            "Cache dump panicked for {}, clearing stale cache",
            root_dir.display()
          );
          let cache_dir = utils::fs::get_cache_dir(&root_dir);
          let _ = std::fs::remove_dir_all(cache_dir);
        }
        Err(_) => {
          log::warn!(
            "Cache dump timed out for {} after {dump_timeout:?}, skipping save",
            root_dir.display()
          );
          drop(dump_thread);
        }
      }
    }
  }
}

/// Create a new project entry for the given directory
fn load_project(project_dir: &Path) -> anyhow::Result<Arc<ProjectEntry>> {
  log::info!("Loading project: {}", project_dir.display());
  let cache_dir = utils::fs::get_cache_dir(project_dir);

  let fresh = std::env::var("TYPEDOWN_NO_CACHE").is_ok_and(|value| value == "1" || value == "true");
  let (session, serialized) = if fresh {
    (CacheSession::empty(), None)
  } else {
    CacheSession::open(&cache_dir).unwrap_or_else(|_| {
      // If cache dir is inaccessible, proceed without cache
      (CacheSession::empty(), None)
    })
  };

  // catch_unwind guards against panics in corrupted cache deserialization
  let storage = match serialized {
    Some(data) => {
      match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let arc = QueryStorage::from_serialized(data);
        Arc::try_unwrap(arc).unwrap_or_else(|arc| (*arc).clone())
      })) {
        Ok(storage) => storage,
        Err(_) => {
          log::warn!("Failed to load incremental cache, starting fresh");
          let _ = std::fs::remove_dir_all(&cache_dir);
          QueryStorage::default()
        }
      }
    }
    None => QueryStorage::default(),
  };

  let db = TypedownDatabase { storage };

  let host = RwLock::new(AnalysisHost::new(db, project_dir.into())?);

  Ok(Arc::new(ProjectEntry {
    root_dir: project_dir.into(),
    host,
    cache: session,
  }))
}

/// Walk up from `start` until a directory containing `typedown.yaml` or `typedown.yml` is found
fn find_project_root(start: &Path) -> anyhow::Result<PathBuf> {
  let mut current = start;
  loop {
    if current.join("typedown.yaml").exists() || current.join("typedown.yml").exists() {
      return Ok(current.to_path_buf());
    }
    match current.parent() {
      Some(parent) => current = parent,
      None => {
        anyhow::bail!(
          "No typedown.yaml found in any ancestor of {}",
          start.display()
        );
      }
    }
  }
}
