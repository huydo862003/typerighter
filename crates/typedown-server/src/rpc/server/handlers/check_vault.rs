use rayon::iter::{IntoParallelIterator, ParallelIterator};
use ropey::Rope;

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

use crate::core::analysis::Analysis;

use crate::rpc::contract::{RpcResult, TdDiagnosticItem, TdDiagnosticReport};

pub(in crate::rpc::server) fn check_vault(analysis: &Analysis) -> RpcResult<TdDiagnosticReport> {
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
      let relative_path =
        typedown_types::path::normalize_path(path.strip_prefix(&root_dir).unwrap_or(path));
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
