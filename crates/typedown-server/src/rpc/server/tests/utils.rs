use crate::core::analysis::Analysis;
use crate::rpc::contract::{TdFileMetadata, TdSidebarItem, TdSsgFlags};
use crate::rpc::link_graph::get_link_graph;
use crate::rpc::server::watcher::has_sidebar_metadata_changed;
use rustc_hash::FxHashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
use typedown_lang::db::{QueryStorage, TypedownDatabase};

/* Fixtures & Setup Helpers */

pub(super) fn make_item(label: Option<&str>, show_in_search: bool) -> TdSidebarItem {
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

pub(super) fn setup_link_graph_analysis() -> Analysis {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });

  let mut db = TypedownDatabase {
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

  let files = FxHashMap::from_iter([
    (
      root.join("typedown.yaml"),
      File::new(
        &mut db,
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
        &mut db,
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
        &mut db,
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
        &mut db,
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
        &mut db,
        FileHandle::Content(
          root.join("card.td"),
          card_content.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
  ]);

  let project = Project::new(&mut db, root, files, None);
  Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  )
}

/* Snapshot Serializers */

// Evaluate sidebar metadata change detection as CHANGED or UNCHANGED
pub(super) fn get_sidebar_change_snapshot(
  old_item: Option<&TdSidebarItem>,
  new_item: Option<&TdSidebarItem>,
) -> String {
  if has_sidebar_metadata_changed(old_item, new_item) {
    "CHANGED".to_string()
  } else {
    "UNCHANGED".to_string()
  }
}

// Execute get_link_graph and sort nodes and edges deterministically
pub(super) fn get_link_graph_snapshot(analysis: &Analysis) -> String {
  let result = get_link_graph(analysis)
    .ok()
    .expect("link_graph should succeed");
  let mut nodes: Vec<String> = result["nodes"]
    .as_array()
    .expect("nodes array")
    .iter()
    .map(|node| {
      format!(
        "NODE {} type={} schema={} label={}",
        node["id"].as_str().unwrap_or(""),
        node["nodeType"].as_str().unwrap_or(""),
        node["schema"].as_str().unwrap_or("none"),
        node["label"].as_str().unwrap_or(""),
      )
    })
    .collect();
  nodes.sort();

  let mut edges: Vec<String> = result["edges"]
    .as_array()
    .expect("edges array")
    .iter()
    .map(|edge| {
      format!(
        "EDGE {} -> {} ({})",
        edge["source"].as_str().unwrap_or(""),
        edge["target"].as_str().unwrap_or(""),
        edge["kind"].as_str().unwrap_or(""),
      )
    })
    .collect();
  edges.sort();

  let mut lines = nodes;
  lines.extend(edges);
  lines.join("\n")
}
