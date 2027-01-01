use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use lsp_server::Notification;
use lsp_types::notification::{Notification as _, PublishDiagnostics};
use lsp_types::{Diagnostic, NumberOrString, PublishDiagnosticsParams};
use rayon::prelude::*;
use ropey::Rope;
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::check_schemas::check_schemas;
use typedown_lang::db::derived::evaluate::evaluate_config::evaluate_config;
use typedown_lang::db::derived::evaluate::evaluate_resource::evaluate_resource;
use typedown_lang::db::derived::evaluate::evaluate_typ::evaluate_typ;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::file_document_symbols::file_document_symbols;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::db::derived::typechecker::typecheck::typecheck;
use typedown_lang::db::types::{File, Project, ProjectRedNode};
use typedown_lang::db::utils::{find_file_by_resource_name, is_content_file};
use typedown_lang::integrations::lint::lint_markdown;
use typedown_lang::syntax::ast::{
  AstNode, MdFootnoteDefinition, MdFootnoteRef, MdWikiLink, SourceFile,
};
use typedown_lang::syntax::diagnostic::{Severity, TdDiagnostic, TdDiagnosticKind};
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;

use crate::core::analysis::Analysis;
use crate::core::utils::position::byte_offset_to_lsp_position;
use crate::core::utils::uri::path_to_uri;

use super::DiagnosticsOptions;
use super::utils::convert_to_lsp_diagnostic;

pub fn publish_diagnostics_for_project(analysis: &Analysis) -> Vec<Notification> {
  let db = analysis.db.as_ref();
  let project = analysis.project;
  let files = project.value(db).files.clone();

  let mut notifications: Vec<Notification> = files
    .par_iter()
    .filter(|(path, _)| is_content_file(path))
    .filter_map(|(path, file)| {
      let rope = analysis.file_rope(path)?;
      Some(get_diagnostics_for_file(
        analysis,
        db,
        project,
        path,
        *file,
        &rope,
        DiagnosticsOptions {
          include_lint: false,
        },
      ))
    })
    .collect();

  // Config file diagnostics (typedown.yaml)
  let config_result = evaluate_config(db, project);
  let config_diagnostics = config_result.value(db).diagnostics.clone();
  if !config_diagnostics.is_empty() {
    let root_dir = project.value(db).root_dir.clone();
    let config_path = root_dir.join("typedown.yaml");
    let alt_path = root_dir.join("typedown.yml");
    let path = if files.contains_key(&config_path) {
      &config_path
    } else {
      &alt_path
    };
    let scheme = analysis
      .scheme_map
      .get(path)
      .map(|scheme| scheme.as_str())
      .unwrap_or("file");
    let uri = path_to_uri(path, scheme);
    let diagnostics: Vec<Diagnostic> = config_diagnostics
      .iter()
      .map(|diagnostic| Diagnostic {
        range: lsp_types::Range::default(),
        severity: Some(lsp_types::DiagnosticSeverity::ERROR),
        code: Some(NumberOrString::String(diagnostic.code_str().into())),
        source: Some("typedown".into()),
        message: diagnostic.message(),
        ..Default::default()
      })
      .collect();
    notifications.push(Notification::new(
      PublishDiagnostics::METHOD.to_string(),
      PublishDiagnosticsParams {
        uri,
        diagnostics,
        version: None,
      },
    ));
  }

  // Check for duplicate schema files
  let schema_check = check_schemas(db, project);
  for diagnostic in &schema_check.value(db).diagnostics {
    if let TdDiagnostic {
      kind: TdDiagnosticKind::DuplicateSchemaName { path, .. },
      ..
    } = diagnostic
    {
      let root_dir = &get_vault_config(db, project).value(db).root_dir;
      let full_path = root_dir.join(path);
      let scheme = analysis
        .scheme_map
        .get(&full_path)
        .map(|scheme| scheme.as_str())
        .unwrap_or("file");
      let uri = path_to_uri(&full_path, scheme);
      notifications.push(Notification::new(
        PublishDiagnostics::METHOD.to_string(),
        PublishDiagnosticsParams {
          uri,
          diagnostics: vec![Diagnostic {
            range: lsp_types::Range::default(),
            severity: Some(lsp_types::DiagnosticSeverity::ERROR),
            code: Some(lsp_types::NumberOrString::String(
              diagnostic.code_str().into(),
            )),
            source: Some("typedown".into()),
            message: diagnostic.message(),
            ..Default::default()
          }],
          version: None,
        },
      ));
    }
  }

  notifications
}

pub fn publish_diagnostics_for_file(analysis: &Analysis, target: &Path) -> Vec<Notification> {
  if !is_content_file(target) {
    return vec![];
  }

  let db = analysis.db.as_ref();
  let project = analysis.project;
  let files = &project.value(db).files;

  let Some(file) = files.get(target) else {
    return vec![];
  };
  let Some(rope) = analysis.file_rope(target) else {
    return vec![];
  };
  vec![get_diagnostics_for_file(
    analysis,
    db,
    project,
    target,
    *file,
    &rope,
    DiagnosticsOptions { include_lint: true },
  )]
}

fn get_diagnostics_for_file(
  analysis: &Analysis,
  db: &TypedownDatabase,
  project: Project,
  path: &Path,
  file: File,
  rope: &Rope,
  options: DiagnosticsOptions,
) -> Notification {
  // Parse errors
  let parse_result = parse_file(db, project, file);
  let mut td_diagnostics: Vec<TdDiagnostic> = parse_result.value(db).diagnostics.clone().to_vec();

  // Typecheck errors
  let root = parse_result.value(db).ast.clone().node.clone();
  let project_node = ProjectRedNode::new(project, file, root);
  let typecheck_result = typecheck(db, project_node);
  td_diagnostics.extend(
    typecheck_result
      .value(db)
      .diagnostics
      .clone()
      .iter()
      .cloned(),
  );

  // Evaluation errors
  if let Some(symbol) = file_symbol(db, project, file).value(db).value {
    if symbol.value(db).kind.is_schema() {
      let evaluated_result = evaluate_typ(db, symbol);
      td_diagnostics.extend(
        evaluated_result
          .value(db)
          .diagnostics
          .clone()
          .iter()
          .cloned(),
      );
    } else {
      let evaluated_result = evaluate_resource(db, symbol);
      td_diagnostics.extend(
        evaluated_result
          .value(db)
          .diagnostics
          .clone()
          .iter()
          .cloned(),
      );
    }
  }

  let mut lsp_diagnostics: Vec<Diagnostic> = td_diagnostics
    .iter()
    .filter_map(|diagnostic| convert_to_lsp_diagnostic(diagnostic, rope))
    .collect();

  // Lint warnings (skipped during full vault passes)
  if options.include_lint {
    let root = parse_result.value(db).ast.clone().node.clone();
    if let Some(body) = SourceFile::cast(root.clone()).and_then(|source_file| source_file.body()) {
      for diagnostic in lint_markdown(&body) {
        lsp_diagnostics.push(lint_diag_to_lsp(&diagnostic, rope));
      }
      for diagnostic in lint_body(db, project, body.syntax()) {
        lsp_diagnostics.push(lint_diag_to_lsp(&diagnostic, rope));
      }
    }

    for diagnostic in lint_duplicate_block_ids(db, project, file) {
      lsp_diagnostics.push(lint_diag_to_lsp(&diagnostic, rope));
    }
  }

  let scheme = analysis
    .scheme_map
    .get(path)
    .map(String::as_str)
    .unwrap_or("file");
  let uri = path_to_uri(path, scheme);
  let params = PublishDiagnosticsParams {
    uri,
    diagnostics: lsp_diagnostics,
    version: None,
  };

  Notification::new(PublishDiagnostics::METHOD.to_string(), params)
}

// Broken wiki links, broken footnote refs, and unused footnote definitions
fn lint_body(db: &TypedownDatabase, project: Project, node: &RedNode) -> Vec<TdDiagnostic> {
  let mut diagnostics = Vec::new();
  let mut footnote_references: Vec<(String, usize, usize)> = Vec::new();
  let mut footnote_definitions: BTreeMap<String, (usize, usize)> = BTreeMap::new();

  lint_body_walk(
    db,
    project,
    node,
    &mut diagnostics,
    &mut footnote_references,
    &mut footnote_definitions,
  );

  let referenced: BTreeSet<&str> = footnote_references
    .iter()
    .map(|(label, _, _)| label.as_str())
    .collect();

  for (label, start, end) in &footnote_references {
    if !footnote_definitions.contains_key(label) {
      diagnostics.push(TdDiagnostic {
        kind: TdDiagnosticKind::BrokenFootnoteRef {
          label: label.clone(),
        },
        severity: Severity::Warning,
        start_offset: *start,
        end_offset: *end,
      });
    }
  }

  for (label, (start, end)) in &footnote_definitions {
    if !referenced.contains(label.as_str()) {
      diagnostics.push(TdDiagnostic {
        kind: TdDiagnosticKind::UnusedFootnoteDefinition {
          label: label.clone(),
        },
        severity: Severity::Warning,
        start_offset: *start,
        end_offset: *end,
      });
    }
  }

  diagnostics
}

fn lint_body_walk(
  db: &TypedownDatabase,
  project: Project,
  node: &RedNode,
  diagnostics: &mut Vec<TdDiagnostic>,
  footnote_references: &mut Vec<(String, usize, usize)>,
  footnote_definitions: &mut BTreeMap<String, (usize, usize)>,
) {
  for child in node.children() {
    match child.kind() {
      SyntaxKind::MdWikiLink => {
        if let Some(wiki_link) = MdWikiLink::cast(child.clone()) {
          let resource_name = wiki_link.resource_name();
          if !resource_name.is_empty()
            && find_file_by_resource_name(db, project, resource_name.as_str()).is_none()
          {
            let (start, end) = child.trimmed_range();
            diagnostics.push(TdDiagnostic {
              kind: TdDiagnosticKind::BrokenWikiLink {
                resource_name: resource_name.to_string(),
              },
              severity: Severity::Warning,
              start_offset: start,
              end_offset: end,
            });
          }
        }
      }
      SyntaxKind::MdFootnoteRef => {
        if let Some(footnote_ref) = MdFootnoteRef::cast(child.clone()) {
          let (start, end) = child.trimmed_range();
          footnote_references.push((footnote_ref.label().to_string(), start, end));
        }
      }
      SyntaxKind::MdFootnoteDefinition => {
        if let Some(footnote) = MdFootnoteDefinition::cast(child.clone()) {
          let (start, end) = child.trimmed_range();
          footnote_definitions.insert(footnote.label().to_string(), (start, end));
        }
        // Recurse into definition body to lint wiki links inside footnotes
        lint_body_walk(
          db,
          project,
          &child,
          diagnostics,
          footnote_references,
          footnote_definitions,
        );
      }
      _ => {
        lint_body_walk(
          db,
          project,
          &child,
          diagnostics,
          footnote_references,
          footnote_definitions,
        );
      }
    }
  }
}

/// Warn for duplicate block IDs (same `^id` appearing more than once in a file)
fn lint_duplicate_block_ids(
  db: &TypedownDatabase,
  project: Project,
  file: File,
) -> Vec<TdDiagnostic> {
  let symbols = file_document_symbols(db, project, file);
  let mut seen: BTreeMap<String, bool> = BTreeMap::new();
  let mut diagnostics = Vec::new();
  for symbol in symbols {
    use typedown_lang::db::types::SymbolKind;
    if let SymbolKind::DocumentBlockId(_, _, ref project_node, ref block_id) =
      symbol.value(db).kind.clone()
      && seen.insert(block_id.to_string(), true).is_some()
    {
      let (start, end) = project_node.node.trimmed_range();
      diagnostics.push(TdDiagnostic {
        kind: TdDiagnosticKind::DuplicateBlockId {
          block_id: block_id.to_string(),
        },
        severity: Severity::Warning,
        start_offset: start,
        end_offset: end,
      });
    }
  }
  diagnostics
}

fn lint_diag_to_lsp(lint: &TdDiagnostic, rope: &Rope) -> Diagnostic {
  let (start, end) = lint.offsets();
  let start = start.min(rope.len_bytes());
  let end = end.min(rope.len_bytes());
  Diagnostic {
    range: lsp_types::Range {
      start: byte_offset_to_lsp_position(rope, start),
      end: byte_offset_to_lsp_position(rope, end),
    },
    severity: Some(lsp_types::DiagnosticSeverity::WARNING),
    code: Some(NumberOrString::String(lint.code_str().into())),
    source: Some("typedown".into()),
    message: lint.message(),
    ..Default::default()
  }
}

#[cfg(test)]
mod tests;
