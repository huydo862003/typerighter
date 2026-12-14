use std::{
  fmt::Debug,
  path::{Path, PathBuf},
  sync::{Arc, RwLock},
};

use dashmap::DashMap;
use dashmap::mapref::entry::Entry;
use typedown_incremental::QueryStorage;
use typedown_lang::db::TypedownDatabase;

use crate::core::analysis_host::AnalysisHost;

pub struct ProjectEntry {
  pub root_dir: PathBuf,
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

impl Multiproject {
  pub fn projects(&self) -> impl Iterator<Item = Arc<ProjectEntry>> {
    self.projects.iter().map(|entry| entry.value().clone())
  }

  /// Load or return an existing project for the nearest vault root above `nested_dir`
  pub fn load_nearest_project(&self, nested_dir: &Path) -> anyhow::Result<Arc<ProjectEntry>> {
    let project_dir = find_project_root(nested_dir)?;

    match self.projects.entry(project_dir.clone()) {
      Entry::Occupied(entry) => Ok(entry.get().clone()),
      Entry::Vacant(entry) => {
        let project = load_project(&project_dir)?;
        entry.insert(project.clone());
        Ok(project)
      }
    }
  }
}

/// Create a new project entry for the given directory
fn load_project(project_dir: &Path) -> anyhow::Result<Arc<ProjectEntry>> {
  log::info!("Loading project: {}", project_dir.display());

  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let host = RwLock::new(AnalysisHost::new(db, project_dir.into())?);

  Ok(Arc::new(ProjectEntry {
    root_dir: project_dir.into(),
    host,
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
        anyhow::bail!("No typedown.yaml found above {}", start.display())
      }
    }
  }
}
