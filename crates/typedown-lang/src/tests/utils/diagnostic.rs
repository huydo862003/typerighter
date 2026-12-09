//! Diagnostic rendering helpers for tests

use crate::syntax::diagnostic::TdDiagnostic;

// Render diagnostics as a deterministic list (returns "[]" when empty)
pub fn render_diagnostics(diagnostics: &[TdDiagnostic]) -> String {
  if diagnostics.is_empty() {
    return "[]".to_string();
  }
  diagnostics
    .iter()
    .map(|diagnostic| {
      format!(
        "  {} [{}..{}]: {}",
        diagnostic.code_str(),
        diagnostic.start_offset,
        diagnostic.end_offset,
        diagnostic.message()
      )
    })
    .collect::<Vec<_>>()
    .join("\n")
}

// Render a diagnostics section with a header label (returns "diagnostics: []" when empty)
pub fn render_diagnostics_section(diagnostics: &[TdDiagnostic]) -> String {
  if diagnostics.is_empty() {
    "diagnostics: []".to_string()
  } else {
    format!("diagnostics:\n{}", render_diagnostics(diagnostics))
  }
}

// Format diagnostics as a deterministic list (returns "(no diagnostics)" when empty)
pub fn format_diagnostics(diagnostics: &[TdDiagnostic]) -> String {
  if diagnostics.is_empty() {
    return "(no diagnostics)".to_string();
  }
  diagnostics
    .iter()
    .map(|diagnostic| format!("[{}] {}", diagnostic.code_str(), diagnostic.message()))
    .collect::<Vec<_>>()
    .join("\n")
}

// Format diagnostics with byte spans and source text slice
pub fn format_diagnostics_with_spans(diagnostics: &[TdDiagnostic], source: &str) -> String {
  if diagnostics.is_empty() {
    return "(no diagnostics)".to_string();
  }
  diagnostics
    .iter()
    .map(|diagnostic| {
      let slice = source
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
    })
    .collect::<Vec<_>>()
    .join("\n")
}
