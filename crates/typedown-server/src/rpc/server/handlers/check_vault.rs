use rustc_hash::FxHashSet;
use std::path::PathBuf;

use ropey::Rope;
use typedown_incremental::tasks::iter::{IntoParallelIterator, ParallelIterator};

use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::check_schemas::check_schemas;
use typedown_lang::db::derived::evaluate::evaluate_resource::evaluate_resource;
use typedown_lang::db::derived::evaluate::evaluate_typ::evaluate_typ;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::resolve::resolve;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::db::derived::typechecker::typecheck::typecheck;
use typedown_lang::db::types::{File, Project, ProjectRedNode};
use typedown_lang::db::utils::{is_content_file, is_typ_file};
use typedown_lang::integrations::lint::lint_markdown;
use typedown_lang::syntax::ast::{AstNode, SourceFile};
use typedown_lang::syntax::diagnostic::{Severity, TdDiagnostic, TdDiagnosticKind};
use typedown_types::path::normalize_path;

use crate::core::analysis::Analysis;
use crate::lsp::notification::diagnostics::DiagnosticsOptions;

use crate::rpc::contract::{RpcResult, TdDiagnosticItem, TdDiagnosticReport};

#[derive(Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::rpc::server) struct CheckVaultOptions {
  pub include_lint: bool,
}

pub(in crate::rpc::server) fn check_vault(
  analysis: &Analysis,
  options: &CheckVaultOptions,
) -> RpcResult<TdDiagnosticReport> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let config = get_vault_config(db, project);
  let root_dir = &config.value(db).root_dir;
  let files = &project.value(db).files;

  /* Collect eligible files before the parallel phase */
  let entries: Vec<_> = files
    .iter()
    .filter(|(path, _)| path.starts_with(&*root_dir) && is_content_file(path) && !is_typ_file(path))
    .map(|(path, &file)| {
      let relative_path = normalize_path(path.strip_prefix(root_dir).unwrap_or(path));
      (file, relative_path, path.clone())
    })
    .collect();

  let file_count = entries.len() as u32;

  /* Collect raw diagnostics in parallel (no rope needed yet) */
  let per_file: Vec<(String, PathBuf, Vec<TdDiagnostic>)> = entries
    .into_par_iter()
    .map(|(file, relative_path, path)| {
      let diagnostics = collect_raw_diagnostics(
        db,
        project,
        file,
        &DiagnosticsOptions {
          include_lint: options.include_lint,
        },
      );
      (relative_path, path, diagnostics)
    })
    .collect();

  /* Convert byte offsets to line/column, building ropes only for files with diagnostics */
  let mut all_diagnostics = Vec::new();

  for (filepath, path, diagnostics) in &per_file {
    if diagnostics.is_empty() {
      continue;
    }
    let Some(rope) = analysis.file_rope(path) else {
      continue;
    };
    convert_diagnostics(diagnostics, filepath, &rope, &mut all_diagnostics);
  }

  // Check for duplicate schema files
  let schema_check = check_schemas(db, project);
  for schema_diagnostic in &schema_check.value(db).diagnostics {
    let filepath = if let TdDiagnostic {
      kind: TdDiagnosticKind::DuplicateSchemaName { path, .. },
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

// Collect all diagnostics for a file without converting offsets
fn collect_raw_diagnostics(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  options: &DiagnosticsOptions,
) -> Vec<TdDiagnostic> {
  // Parse errors (spawn_task: free calling thread for work-stealing in par_iter)
  let parse_result = parse_file(db, project, file);
  let mut diagnostics: Vec<TdDiagnostic> = parse_result.value(db).diagnostics.clone().to_vec();

  // Typecheck and name resolution errors
  let root = parse_result.value(db).ast.clone().node.clone();
  let project_node = ProjectRedNode::new(project, file, root);
  let typecheck_result = typecheck(db, project_node.clone());
  diagnostics.extend(
    typecheck_result
      .value(db)
      .diagnostics
      .clone()
      .iter()
      .cloned(),
  );
  let resolve_result = resolve(db, project_node);
  diagnostics.extend(resolve_result.value(db).diagnostics.clone().iter().cloned());

  // Evaluation errors
  if let Some(symbol) = file_symbol(db, project, file).value(db).value {
    if symbol.value(db).kind.is_schema() {
      let evaluate_result = evaluate_typ(db, symbol);
      diagnostics.extend(
        evaluate_result
          .value(db)
          .diagnostics
          .clone()
          .iter()
          .cloned(),
      );
    } else {
      let evaluate_result = evaluate_resource(db, symbol);
      diagnostics.extend(
        evaluate_result
          .value(db)
          .diagnostics
          .clone()
          .iter()
          .cloned(),
      );
    }
  }

  // Lint warnings
  if options.include_lint {
    let root = parse_result.value(db).ast.clone().node;
    if let Some(body) = SourceFile::cast(root.clone()).and_then(|source_file| source_file.body()) {
      diagnostics.extend(lint_markdown(&body));
    }
  }

  diagnostics
}

// Convert raw diagnostics to items with line/column coordinates, deduplicating by position
fn convert_diagnostics(
  diagnostics: &[TdDiagnostic],
  filepath: &str,
  rope: &Rope,
  output: &mut Vec<TdDiagnosticItem>,
) {
  // Deduplicate diagnostics by (code, line, column)
  let mut seen = FxHashSet::default();
  for diagnostic in diagnostics {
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
    output.push(TdDiagnosticItem {
      filepath: filepath.to_string(),
      line,
      column,
      severity: severity.to_string(),
      code,
      message: diagnostic.message(),
    });
  }
}
