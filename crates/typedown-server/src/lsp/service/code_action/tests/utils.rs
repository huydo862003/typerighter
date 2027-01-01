use super::super::resolve_code_action;
use crate::core::analysis::Analysis;
use crate::core::utils::uri::path_to_uri;
use lsp_types::{
  CodeActionContext, CodeActionKind, CodeActionOrCommand, CodeActionParams, Position, Range,
  TextDocumentIdentifier, Uri,
};
use rustc_hash::FxHashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
use typedown_lang::db::{QueryStorage, TypedownDatabase};

pub(super) const VAULT_CONFIG: &str = r#"version: "1"
vault:
  root_dir: "."
"#;

pub(super) const SCHEMA_TASK: &str = r#"---
_type: schema
properties:
  title:
    type: string
  status:
    type: ['todo', 'in_progress', 'done']
  assignee:
    type: Person?
---
"#;

pub(super) const SCHEMA_PERSON: &str = r#"---
_type: schema
properties:
  name:
    type: string
  active:
    type: boolean
---
"#;

// Pet references Person via owner field
pub(super) const SCHEMA_PET: &str = r#"---
_type: schema
properties:
  name:
    type: string
  owner:
    type: Person
---
"#;

pub(super) fn setup(content: &str) -> (Analysis, Uri) {
  setup_with_schemas(content, &[])
}

pub(super) fn setup_with_schemas(content: &str, extra_schemas: &[(&str, &str)]) -> (Analysis, Uri) {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let types_root = root.join("_types");
  let test_path = root.join("file.td");
  let uri = path_to_uri(&test_path, "file");

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let mut files = FxHashMap::from_iter([
    (
      root.join("typedown.yaml"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("typedown.yaml"),
          VAULT_CONFIG.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      types_root.join("Task.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          types_root.join("Task.td"),
          SCHEMA_TASK.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      types_root.join("Person.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          types_root.join("Person.td"),
          SCHEMA_PERSON.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      test_path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(test_path, content.to_string(), FileMetadata::default()),
      ),
    ),
  ]);

  for (name, schema_content) in extra_schemas {
    let schema_path = types_root.join(format!("{name}.td"));
    files.insert(
      schema_path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(
          schema_path,
          schema_content.to_string(),
          FileMetadata::default(),
        ),
      ),
    );
  }

  let project = Project::new(&mut db, root, files, None);
  let analysis = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );

  (analysis, uri)
}

pub(super) fn make_params(uri: Uri) -> CodeActionParams {
  make_params_at(uri, 0, 0)
}

pub(super) fn make_params_at(uri: Uri, line: u32, character: u32) -> CodeActionParams {
  CodeActionParams {
    text_document: TextDocumentIdentifier { uri },
    range: Range {
      start: Position { line, character },
      end: Position { line, character },
    },
    context: CodeActionContext::default(),
    work_done_progress_params: Default::default(),
    partial_result_params: Default::default(),
  }
}

pub(super) fn make_params_with_only(
  uri: Uri,
  line: u32,
  character: u32,
  only: Vec<CodeActionKind>,
) -> CodeActionParams {
  CodeActionParams {
    text_document: TextDocumentIdentifier { uri },
    range: Range {
      start: Position { line, character },
      end: Position { line, character },
    },
    context: CodeActionContext {
      only: Some(only),
      ..Default::default()
    },
    work_done_progress_params: Default::default(),
    partial_result_params: Default::default(),
  }
}

fn get_short_uri(uri: &Uri) -> &str {
  let raw = uri.as_str();
  raw
    .strip_prefix("file:///C:")
    .or_else(|| raw.strip_prefix("file://"))
    .unwrap_or(raw)
}

// Serialize resolve_code_action output into a deterministic snapshot string
pub(super) fn get_code_action_snapshot(analysis: &Analysis, params: CodeActionParams) -> String {
  let Some(actions) = resolve_code_action(analysis, params) else {
    return "NONE".to_string();
  };
  let mut blocks: Vec<(String, String, String)> = actions
    .into_iter()
    .map(|item| match item {
      CodeActionOrCommand::CodeAction(action) => {
        let kind = action
          .kind
          .as_ref()
          .map(|action_kind| action_kind.as_str().to_string())
          .unwrap_or_else(|| "none".to_string());
        let mut lines = vec![format!("ACTION [{}] {}", kind, action.title)];
        if let Some(edit) = action.edit
          && let Some(changes) = edit.changes
        {
          let mut entries: Vec<_> = changes.into_iter().collect();
          entries.sort_by(|left, right| left.0.as_str().cmp(right.0.as_str()));
          for (uri, edits) in entries {
            let short = get_short_uri(&uri);
            for text_edit in edits {
              lines.push(format!(
                "  EDIT {} [{}:{}-{}:{}] -> {:?}",
                short,
                text_edit.range.start.line,
                text_edit.range.start.character,
                text_edit.range.end.line,
                text_edit.range.end.character,
                text_edit.new_text,
              ));
            }
          }
        }
        if let Some(command) = action.command {
          let arguments = command
            .arguments
            .unwrap_or_default()
            .into_iter()
            .map(|value| value.to_string().replace("file:///C:", "file://"))
            .collect::<Vec<_>>()
            .join(", ");
          lines.push(format!(
            "  COMMAND {} ({}) [{}]",
            command.command, command.title, arguments
          ));
        }
        (kind, action.title, lines.join("\n"))
      }
      CodeActionOrCommand::Command(command) => (
        "command".to_string(),
        command.title.clone(),
        format!("COMMAND {} ({})", command.command, command.title),
      ),
    })
    .collect();
  blocks.sort_by(|left, right| (&left.0, &left.1).cmp(&(&right.0, &right.1)));
  if blocks.is_empty() {
    "NONE".to_string()
  } else {
    blocks
      .into_iter()
      .map(|(_, _, block)| block)
      .collect::<Vec<_>>()
      .join("\n")
  }
}
