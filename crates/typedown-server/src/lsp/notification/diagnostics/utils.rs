use lsp_types::{Diagnostic, DiagnosticSeverity, NumberOrString};
use ropey::Rope;
use typedown_lang::syntax::diagnostic::Severity;
use typedown_lang::syntax::diagnostic::TdDiagnostic;

use crate::core::utils::position::byte_offset_to_lsp_position;

/* Convert our diagnostics to lsp diagnostics */
pub(super) fn convert_to_lsp_diagnostic(
  diagnostic: &TdDiagnostic,
  rope: &Rope,
) -> Option<Diagnostic> {
  let (start_offset, end_offset) = diagnostic.offsets();

  let start_offset = start_offset.min(rope.len_bytes());
  let end_offset = end_offset.min(rope.len_bytes());

  let range = lsp_types::Range {
    start: byte_offset_to_lsp_position(rope, start_offset),
    end: byte_offset_to_lsp_position(rope, end_offset),
  };

  let severity = match diagnostic.severity {
    Severity::Error => DiagnosticSeverity::ERROR,
    Severity::Warning => DiagnosticSeverity::WARNING,
  };

  Some(Diagnostic {
    range,
    severity: Some(severity),
    code: Some(NumberOrString::String(diagnostic.code_str().into())),
    source: Some("typedown".into()),
    message: diagnostic.message(),
    ..Default::default()
  })
}
