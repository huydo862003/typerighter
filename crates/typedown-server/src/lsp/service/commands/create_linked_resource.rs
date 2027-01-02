// Creates a new .td file with templated frontmatter and inserts fref() at the source location

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use lsp_server::Connection;
use lsp_types::{
  ApplyWorkspaceEditParams, CreateFile, DocumentChangeOperation, DocumentChanges, OneOf,
  OptionalVersionedTextDocumentIdentifier, Position, ResourceOp, ShowDocumentParams,
  TextDocumentEdit, TextEdit, Uri, WorkspaceEdit,
};
use serde::{Deserialize, Serialize};
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::evaluate::evaluate_typ::evaluate_typ;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::members::members;
use typedown_lang::db::derived::typechecker::get_symbol_typ::get_symbol_typ;
use typedown_lang::db::types::derived::obj_system::TdStaticTyp;
use typedown_lang::db::types::{Project, Scope, ScopeKind, SymbolKind};

use typedown_types::istr::IStr;
use typedown_types::path::normalize_path;

use crate::core::analysis::Analysis;
use crate::core::utils::uri::{path_to_uri, uri_to_path};
use crate::lsp::service::template::build_template;

static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum InsertContext {
  FrontmatterValue,
  FrontmatterListItem,
  MarkdownBody,
  BackwardLink {
    field: String,
    source_schema: String,
  },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateLinkedResourceArgs {
  pub schema: String,
  pub source_uri: String,
  pub line: u32,
  pub character: u32,
  pub insert_context: InsertContext,
  #[serde(default)]
  pub filename: String,
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub prompts: Vec<super::Prompt>,
}

pub fn execute(
  analysis: &Analysis,
  args: CreateLinkedResourceArgs,
  connection: &Connection,
) -> anyhow::Result<()> {
  if args.filename.is_empty() {
    anyhow::bail!("filename is required");
  }

  // 1. Resolve paths
  let filename = if args.filename.ends_with(".td") {
    args.filename.clone()
  } else {
    format!("{}.td", args.filename)
  };

  let source_uri: Uri = args
    .source_uri
    .parse()
    .map_err(|_| anyhow::anyhow!("invalid source URI"))?;
  let source_path =
    uri_to_path(&source_uri).ok_or_else(|| anyhow::anyhow!("invalid source path"))?;

  let db = analysis.db.as_ref();
  let project = analysis.project;
  let config = get_vault_config(db, project);
  let root_dir = config.value(db).root_dir.clone();

  let target_dir =
    find_nearest_schema_directory(db, project, &args.schema, &root_dir, &source_path);
  let relative_path = resolve_relative_path(&target_dir, &root_dir, &source_path, &filename);
  let absolute_path = root_dir.join(&relative_path);
  let fref_path = format!("/{relative_path}");
  let target_folder = absolute_path.parent().unwrap_or(&root_dir);
  log::info!(
    "createLinkedResource: schema='{}' target_folder='{}' file='{}'",
    args.schema,
    target_folder.display(),
    relative_path
  );

  // 2. Build the new file's frontmatter
  let backward_link = match &args.insert_context {
    InsertContext::BackwardLink {
      field,
      source_schema,
    } => {
      let source_relative =
        normalize_path(source_path.strip_prefix(&root_dir).unwrap_or(&source_path));
      // Resolve field at runtime when empty (multi-candidate case)
      let resolved_field = if field.is_empty() {
        resolve_backward_link_field(db, project, &args.schema, source_schema)
      } else {
        Some(field.clone())
      };
      resolved_field.map(|resolved_field| (resolved_field, format!("/{source_relative}")))
    }
    _ => None,
  };
  let file_label = crate::lsp::service::utils::schema::convert_file_name_to_label(&filename);
  let frontmatter = build_template(
    db,
    project,
    &args.schema,
    backward_link
      .as_ref()
      .map(|(field, path)| (field.as_str(), path.as_str())),
    Some(&file_label),
  );

  // 3. Build the fref text to insert at source cursor
  let fref_text = match &args.insert_context {
    InsertContext::FrontmatterValue => format!(r#"fref("{fref_path}")"#),
    InsertContext::FrontmatterListItem => format!("\n  - fref(\"{fref_path}\")"),
    InsertContext::MarkdownBody => format!(r#"${{fref("{fref_path}")}}"#),
    InsertContext::BackwardLink { .. } => String::new(),
  };

  // 4. Build workspace edit
  let scheme = analysis
    .scheme_map
    .get(&absolute_path)
    .or_else(|| analysis.scheme_map.get(&source_path))
    .map(String::as_str)
    .unwrap_or("file");
  let new_file_uri = path_to_uri(&absolute_path, scheme);

  let target_exists =
    project.value(db).files.contains_key(&absolute_path) || absolute_path.exists();

  let mut operations = Vec::new();
  if !target_exists {
    // Create the new file
    operations.push(DocumentChangeOperation::Op(ResourceOp::Create(
      CreateFile {
        uri: new_file_uri.clone(),
        options: None,
        annotation_id: None,
      },
    )));
    // Write frontmatter to the new file
    operations.push(DocumentChangeOperation::Edit(TextDocumentEdit {
      text_document: OptionalVersionedTextDocumentIdentifier {
        uri: new_file_uri.clone(),
        version: None,
      },
      edits: vec![OneOf::Left(TextEdit {
        range: lsp_types::Range::default(),
        new_text: frontmatter,
      })],
    }));
  } else if let Some((ref link_field, ref link_path)) = backward_link
    && !link_field.is_empty()
    && let Ok(existing_content) = std::fs::read_to_string(&absolute_path)
  {
    let is_list = is_schema_field_list(db, project, &args.schema, link_field);
    if let Some(edit) =
      build_frontmatter_link_edit(&existing_content, link_field, link_path, is_list)
    {
      operations.push(DocumentChangeOperation::Edit(TextDocumentEdit {
        text_document: OptionalVersionedTextDocumentIdentifier {
          uri: new_file_uri.clone(),
          version: None,
        },
        edits: vec![OneOf::Left(edit)],
      }));
    }
  }

  // Insert fref at source cursor (skip for backward links)
  if !fref_text.is_empty() {
    operations.push(DocumentChangeOperation::Edit(TextDocumentEdit {
      text_document: OptionalVersionedTextDocumentIdentifier {
        uri: source_uri,
        version: None,
      },
      edits: vec![OneOf::Left(TextEdit {
        range: lsp_types::Range {
          start: Position {
            line: args.line,
            character: args.character,
          },
          end: Position {
            line: args.line,
            character: args.character,
          },
        },
        new_text: fref_text,
      })],
    }));
  }

  // 5. Apply edit and open target file
  if !operations.is_empty() {
    let edit_params = ApplyWorkspaceEditParams {
      label: Some(format!("Create {}", args.schema)),
      edit: WorkspaceEdit {
        document_changes: Some(DocumentChanges::Operations(operations)),
        ..Default::default()
      },
    };

    let edit_request = lsp_server::Request::new(
      next_request_id(),
      "workspace/applyEdit".to_string(),
      edit_params,
    );
    connection.sender.send(edit_request.into())?;
  }

  let show_request = lsp_server::Request::new(
    next_request_id(),
    "window/showDocument".to_string(),
    ShowDocumentParams {
      uri: new_file_uri,
      external: Some(false),
      take_focus: Some(true),
      selection: None,
    },
  );
  connection.sender.send(show_request.into())?;

  Ok(())
}

fn next_request_id() -> lsp_server::RequestId {
  lsp_server::RequestId::from(REQUEST_COUNTER.fetch_add(1, Ordering::Relaxed) as i32)
}

fn resolve_relative_path(
  target_dir: &Option<PathBuf>,
  root_dir: &Path,
  source_path: &Path,
  filename: &str,
) -> String {
  let dir = target_dir
    .as_deref()
    .unwrap_or_else(|| source_path.parent().unwrap_or(root_dir));
  let relative_directory = normalize_path(dir.strip_prefix(root_dir).unwrap_or(dir));
  if relative_directory.is_empty() {
    filename.to_string()
  } else {
    format!("{relative_directory}/{filename}")
  }
}

// Find the directory with existing files of this schema nearest to the source file
fn find_nearest_schema_directory(
  db: &TypedownDatabase,
  project: Project,
  schema_name: &str,
  root_dir: &Path,
  source_path: &Path,
) -> Option<PathBuf> {
  let mut best: Option<PathBuf> = None;
  let mut best_prefix_length = 0;

  for (path, file) in &project.value(db).files {
    if !path.starts_with(root_dir) {
      continue;
    }
    let Some(symbol) = file_symbol(db, project, *file).value(db).value else {
      continue;
    };
    if !matches!(symbol.value(db).kind, SymbolKind::UserDefinedResource(_, _)) {
      continue;
    }
    if get_symbol_typ(db, symbol)
      .value(db)
      .typ
      .clone()
      .is_none_or(|typ| typ.display_name(db) != schema_name)
    {
      continue;
    }
    let Some(dir) = path.parent() else { continue };
    let prefix_length = common_prefix_len(dir, source_path);
    if prefix_length > best_prefix_length {
      best_prefix_length = prefix_length;
      best = Some(dir.to_path_buf());
    }
  }
  best
}

fn common_prefix_len(left_path: &Path, right_path: &Path) -> usize {
  left_path
    .components()
    .zip(right_path.components())
    .take_while(|(left_component, right_component)| left_component == right_component)
    .count()
}

// Find the field on target_schema that references source_schema
fn resolve_backward_link_field(
  db: &TypedownDatabase,
  project: Project,
  target_schema: &str,
  source_schema: &str,
) -> Option<String> {
  let scope = Scope::new(db, ScopeKind::Project(project));
  let target_schema_key = IStr::new(target_schema);
  let symbol = *members(db, scope)
    .value(db)
    .members
    .get(&target_schema_key)?;
  let typ = evaluate_typ(db, symbol).value(db).typ.clone()?;
  let schema = typ.as_td_schema_typ()?;

  for (field_name, descriptor) in &schema.value(db).fields {
    // Computed fields cannot be assigned on instances
    if descriptor.computed_func.is_some() {
      continue;
    }
    let matches = descriptor.field_typ.resolve(db).is_some_and(|field_typ| {
      display_name_references_schema(&field_typ.display_name(db), source_schema)
    });
    if matches {
      return Some(field_name.to_string());
    }
  }
  None
}

// Match source_schema as a whole identifier token in display_name rather than a raw substring
fn display_name_references_schema(display_name: &str, source_schema: &str) -> bool {
  display_name
    .split(|ch: char| !(ch.is_alphanumeric() || ch == '_'))
    .any(|token| token == source_schema)
}

// Check if a named field on target_schema is a list type
fn is_schema_field_list(
  db: &TypedownDatabase,
  project: Project,
  target_schema: &str,
  field_name: &str,
) -> bool {
  let scope = Scope::new(db, ScopeKind::Project(project));
  let schema_key = IStr::new(target_schema);
  let Some(symbol) = members(db, scope)
    .value(db)
    .members
    .get(&schema_key)
    .copied()
  else {
    return false;
  };
  let Some(typ) = evaluate_typ(db, symbol).value(db).typ.clone() else {
    return false;
  };
  let Some(schema) = typ.as_td_schema_typ() else {
    return false;
  };
  let field_key = IStr::new(field_name);
  schema
    .value(db)
    .fields
    .get(&field_key)
    .is_some_and(|descriptor| crate::lsp::service::utils::schema::is_list_field(db, descriptor))
}

// Build a targeted TextEdit to insert or update a link field inside an existing file's frontmatter
pub(crate) fn build_frontmatter_link_edit(
  content: &str,
  field: &str,
  fref_path: &str,
  is_list: bool,
) -> Option<TextEdit> {
  let lines: Vec<&str> = content.lines().collect();
  if lines.first().map(|line| line.trim()) != Some("---") {
    return None;
  }
  let closing_line = lines
    .iter()
    .enumerate()
    .skip(1)
    .find(|(_, line)| line.trim() == "---")
    .map(|(index, _)| index)?;

  let fref_expr = format!(r#"fref("{fref_path}")"#);
  let prefix = format!("{field}:");

  if let Some((field_line_idx, field_line)) = lines[1..closing_line]
    .iter()
    .enumerate()
    .find(|(_, line)| line.starts_with(&prefix))
    .map(|(offset, line)| (offset + 1, *line))
  {
    let after_colon = &field_line[prefix.len()..];
    let trimmed = after_colon.trim();

    if is_list {
      // Flow list: [ ... ]
      if trimmed.starts_with('[') && trimmed.ends_with(']') {
        let close_col = field_line.rfind(']')? as u32;
        let inner = trimmed[1..trimmed.len() - 1].trim();
        let new_text = if inner.is_empty() {
          fref_expr
        } else {
          format!(", {fref_expr}")
        };
        return Some(TextEdit {
          range: lsp_types::Range {
            start: Position {
              line: field_line_idx as u32,
              character: close_col,
            },
            end: Position {
              line: field_line_idx as u32,
              character: close_col,
            },
          },
          new_text,
        });
      }

      // Block list: append after the last indented item line belonging to this field
      let mut last_idx = field_line_idx;
      while last_idx + 1 < closing_line {
        let next = lines[last_idx + 1];
        if next.starts_with(' ') || next.starts_with('\t') {
          last_idx += 1;
        } else {
          break;
        }
      }
      let end_col = lines[last_idx].len() as u32;
      return Some(TextEdit {
        range: lsp_types::Range {
          start: Position {
            line: last_idx as u32,
            character: end_col,
          },
          end: Position {
            line: last_idx as u32,
            character: end_col,
          },
        },
        new_text: format!("\n  - {fref_expr}"),
      });
    }

    // Scalar field: replace value after `field:`
    return Some(TextEdit {
      range: lsp_types::Range {
        start: Position {
          line: field_line_idx as u32,
          character: prefix.len() as u32,
        },
        end: Position {
          line: field_line_idx as u32,
          character: field_line.len() as u32,
        },
      },
      new_text: format!(" {fref_expr}"),
    });
  }

  // Field missing: insert before closing `---`
  let new_text = if is_list {
    format!("{field}:\n  - {fref_expr}\n")
  } else {
    format!("{field}: {fref_expr}\n")
  };
  Some(TextEdit {
    range: lsp_types::Range {
      start: Position {
        line: closing_line as u32,
        character: 0,
      },
      end: Position {
        line: closing_line as u32,
        character: 0,
      },
    },
    new_text,
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn build_frontmatter_link_edit_inserts_missing_scalar_field() {
    let content = "---\n_type: Task\n---\n";
    let edit = build_frontmatter_link_edit(content, "owner", "/alice.td", false).unwrap();
    assert_eq!(
      edit.range.start,
      Position {
        line: 2,
        character: 0
      }
    );
    assert_eq!(edit.new_text, "owner: fref(\"/alice.td\")\n");
  }

  #[test]
  fn build_frontmatter_link_edit_inserts_missing_list_field() {
    let content = "---\n_type: Task\n---\n";
    let edit = build_frontmatter_link_edit(content, "owners", "/alice.td", true).unwrap();
    assert_eq!(
      edit.range.start,
      Position {
        line: 2,
        character: 0
      }
    );
    assert_eq!(edit.new_text, "owners:\n  - fref(\"/alice.td\")\n");
  }

  #[test]
  fn build_frontmatter_link_edit_replaces_scalar_value() {
    let content = "---\n_type: Task\nowner: fref(\"/bob.td\")\n---\n";
    let edit = build_frontmatter_link_edit(content, "owner", "/alice.td", false).unwrap();
    assert_eq!(
      edit.range.start,
      Position {
        line: 2,
        character: 6
      }
    );
    assert_eq!(edit.new_text, " fref(\"/alice.td\")");
  }

  #[test]
  fn build_frontmatter_link_edit_appends_to_block_list() {
    let content = "---\n_type: Task\nowners:\n  - fref(\"/bob.td\")\n---\n";
    let edit = build_frontmatter_link_edit(content, "owners", "/alice.td", true).unwrap();
    assert_eq!(
      edit.range.start,
      Position {
        line: 3,
        character: 19
      }
    );
    assert_eq!(edit.new_text, "\n  - fref(\"/alice.td\")");
  }

  #[test]
  fn build_frontmatter_link_edit_appends_to_empty_flow_list() {
    let content = "---\n_type: Task\nowners: []\n---\n";
    let edit = build_frontmatter_link_edit(content, "owners", "/alice.td", true).unwrap();
    assert_eq!(
      edit.range.start,
      Position {
        line: 2,
        character: 9
      }
    );
    assert_eq!(edit.new_text, "fref(\"/alice.td\")");
  }

  #[test]
  fn build_frontmatter_link_edit_appends_to_nonempty_flow_list() {
    let content = "---\n_type: Task\nowners: [fref(\"/bob.td\")]\n---\n";
    let edit = build_frontmatter_link_edit(content, "owners", "/alice.td", true).unwrap();
    assert_eq!(
      edit.range.start,
      Position {
        line: 2,
        character: 24
      }
    );
    assert_eq!(edit.new_text, ", fref(\"/alice.td\")");
  }

  #[test]
  fn build_frontmatter_link_edit_returns_none_without_frontmatter() {
    let content = "Just markdown body\n";
    assert!(build_frontmatter_link_edit(content, "owner", "/alice.td", false).is_none());
  }
}
