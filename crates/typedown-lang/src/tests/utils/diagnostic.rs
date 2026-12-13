//! Diagnostic rendering helpers for tests

use crate::syntax::diagnostic::TdDiagnostic;

pub fn format_diagnostics(diagnostics: &[TdDiagnostic], source: Option<&str>) -> String {
  if diagnostics.is_empty() {
    return "(no diagnostics)".to_string();
  }
  diagnostics
    .iter()
    .map(|diagnostic| match source {
      Some(src) => {
        let slice = src
          .get(diagnostic.start_offset..diagnostic.end_offset)
          .unwrap_or("<invalid-span>");
        format!(
          "[{}] {}..{} {:?}: {}",
          diagnostic.code_str(),
          diagnostic.start_offset,
          diagnostic.end_offset,
          slice,
          diagnostic.message()
        )
      }
      None => format!("[{}] {}", diagnostic.code_str(), diagnostic.message()),
    })
    .collect::<Vec<_>>()
    .join("\n")
}
