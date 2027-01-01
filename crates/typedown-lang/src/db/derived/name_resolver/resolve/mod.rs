use typedown_incremental::query_derived;
use typedown_types::istr::IStr;

use crate::db::derived::name_resolver::members::members;
use crate::db::derived::name_resolver::scope::scope;
use crate::syntax::diagnostic::*;

use crate::db::TypedownDatabase;
use crate::db::derived::get_vault_config::get_vault_config;
use crate::db::derived::name_resolver::referee::referee;
use crate::db::types::{File, Project, ProjectRedNode, ResolveResult, SymbolKind};
use crate::db::utils::resolve_fref_path;
use crate::syntax::ast::{
  AstNode, Expr, IdentLit, InterpFragment, MdLinkReferenceDefinition, MdReferenceLink, SourceFile,
  StringLit, YamlOpKind,
};
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;
use typedown_types::either::Either;

#[query_derived(TypedownDatabase)]
pub fn resolve<'db>(db: &'db TypedownDatabase, project_node: ProjectRedNode) -> ResolveResult<'db> {
  let mut diagnostics = vec![];
  collect_unresolved(db, project_node, &mut diagnostics);
  ResolveResult::new(db, diagnostics)
}

fn collect_unresolved(
  db: &TypedownDatabase,
  project_node: ProjectRedNode,
  diagnostics: &mut Vec<TdDiagnostic>,
) {
  let project = project_node.project;
  let file = project_node.file;
  let node = project_node.node;

  // SourceFile: process frontmatter via mapping entries, then also walk the markdown body
  let node = match SourceFile::cast_or_recover(node) {
    Either::Left(source_file) => {
      if let Some(frontmatter) = source_file.frontmatter() {
        collect_unresolved(
          db,
          ProjectRedNode::new(project, file, frontmatter.syntax().clone()),
          diagnostics,
        );
      }
      if let Some(body) = source_file.body() {
        collect_unresolved_in_md_body(db, project, file, body.syntax().clone(), diagnostics);
      }
      return;
    }
    Either::Right(node) => node,
  };

  // Mapping: recurse into each value
  let project_node = ProjectRedNode::new(project, file, node);
  if let Some(entries) = project_node.mapping_entries() {
    for (key, value_node) in entries {
      if key == IStr::constant_builtin_imports() {
        check_imports(db, project_node.clone(), value_node, diagnostics);
        continue;
      }
      collect_unresolved(db, value_node, diagnostics);
    }
    return;
  }

  // Sequence: recurse into each item
  if let Some(items) = project_node.sequence_items() {
    for item in items {
      collect_unresolved(db, item, diagnostics);
    }
    return;
  }

  let node = project_node.node;

  // Identifier: check if it resolves
  let node = match IdentLit::cast_or_recover(node) {
    Either::Left(ident) => {
      if let Some(name) = ident.value()
        && name != IStr::constant_kw_self()
        && name != IStr::constant_kw_null()
        && name != IStr::constant_kw_true()
        && name != IStr::constant_kw_false()
      {
        let project_node = ProjectRedNode::new(project, file, ident.syntax().clone());
        if referee(db, project_node.clone()).value(db).value.is_none() {
          let (trimmed_offset, trimmed_len) = project_node.node.trimmed_range();
          diagnostics.push(
            TdDiagnosticKind::UnresolvedIdentifier {
              name: project_node.node.text().as_str().to_string(),
            }
            .into_error(trimmed_offset, trimmed_offset + trimmed_len),
          );
        }
      }
      return;
    }
    Either::Right(node) => node,
  };

  // Interpolated string: recurse into embedded expressions
  let node = match StringLit::cast_or_recover(node) {
    Either::Left(string_lit) => {
      for fragment in string_lit.fragments() {
        if let Either::Right(interp) = fragment
          && let Some(expr) = interp.expr()
        {
          collect_unresolved(
            db,
            ProjectRedNode::new(project, file, expr.syntax().clone()),
            diagnostics,
          );
        }
      }
      return;
    }
    Either::Right(node) => node,
  };

  // Expr variants
  let Some(expr) = Expr::cast(node) else {
    return;
  };

  match expr {
    Expr::BinaryExpr(binary) => {
      let op_kind = binary.op().and_then(|op| op.kind());
      if let Some(left) = binary.left() {
        collect_unresolved(
          db,
          ProjectRedNode::new(project, file, left.syntax().clone()),
          diagnostics,
        );
      }
      // The right side of a dot expression is a field name, not a free variable
      if !matches!(op_kind, Some(YamlOpKind::Dot))
        && let Some(right) = binary.right()
      {
        collect_unresolved(
          db,
          ProjectRedNode::new(project, file, right.syntax().clone()),
          diagnostics,
        );
      }
    }
    Expr::PrefixExpr(prefix) => {
      if let Some(operand) = prefix.expr() {
        collect_unresolved(
          db,
          ProjectRedNode::new(project, file, operand.syntax().clone()),
          diagnostics,
        );
      }
    }
    Expr::PostfixExpr(postfix) => {
      if let Some(operand) = postfix.expr() {
        collect_unresolved(
          db,
          ProjectRedNode::new(project, file, operand.syntax().clone()),
          diagnostics,
        );
      }
    }
    Expr::CallExpr(call) => {
      // fref() is a builtin that references another file - check it resolves
      let is_fref = call
        .callee()
        .and_then(|callee| IdentLit::cast(callee.syntax().clone()))
        .and_then(|id| id.value())
        .map(|value| value == IStr::constant_fref())
        .unwrap_or(false);
      if is_fref {
        // Only emit when the path is a plain non-empty string (interpolated/missing args are already implicitly invalid and caught by other diagnostics)
        if let Some(first_arg) = call.args().first()
          && let Some(string_lit) = StringLit::cast(first_arg.syntax().clone())
          && !string_lit.is_interpolated()
          && let Some(path) = string_lit.plain_value()
          && !path.is_empty()
        {
          let call_node = call.syntax().clone();
          let (trimmed_offset, trimmed_len) = call_node.trimmed_range();
          let path_str = path.as_str();
          if !path_str.starts_with('/')
            && !path_str.starts_with("./")
            && !path_str.starts_with("../")
          {
            diagnostics.push(
              TdDiagnosticKind::InvalidFrefPath {
                path: path.into_string(),
              }
              .into_error(trimmed_offset, trimmed_offset + trimmed_len),
            );
          } else {
            let call_project_node = ProjectRedNode::new(project, file, call_node);
            if referee(db, call_project_node).value(db).value.is_none() {
              diagnostics.push(
                TdDiagnosticKind::UnresolvedFileRef {
                  path: path.into_string(),
                }
                .into_error(trimmed_offset, trimmed_offset + trimmed_len),
              );
            }
          }
        }
        return;
      }

      // Normal call expression
      if let Some(callee) = call.callee() {
        collect_unresolved(
          db,
          ProjectRedNode::new(project, file, callee.syntax().clone()),
          diagnostics,
        );
      }
      for arg in call.args() {
        collect_unresolved(
          db,
          ProjectRedNode::new(project, file, arg.syntax().clone()),
          diagnostics,
        );
      }
    }
    Expr::IndexExpr(index) => {
      if let Some(expression_part) = index.expr() {
        collect_unresolved(
          db,
          ProjectRedNode::new(project, file, expression_part.syntax().clone()),
          diagnostics,
        );
      }
      for index in index.indices() {
        collect_unresolved(
          db,
          ProjectRedNode::new(project, file, index.syntax().clone()),
          diagnostics,
        );
      }
    }
    Expr::ClosureExpr(closure) => {
      if let Some(body) = closure.body() {
        collect_unresolved(
          db,
          ProjectRedNode::new(project, file, body.syntax().clone()),
          diagnostics,
        );
      }
    }
    Expr::ParenExpr(paren) => {
      if let Some(inner) = paren.expr() {
        collect_unresolved(
          db,
          ProjectRedNode::new(project, file, inner.syntax().clone()),
          diagnostics,
        );
      }
    }
    // Literals, math, code: nothing to resolve
    _ => {}
  }
}

// Walk an MdBody subtree and collect unresolved references inside interpolations
fn collect_unresolved_in_md_body(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: RedNode,
  diagnostics: &mut Vec<TdDiagnostic>,
) {
  let node = match InterpFragment::cast_or_recover(node) {
    Either::Left(interp) => {
      if let Some(expr) = interp.expr() {
        collect_unresolved(
          db,
          ProjectRedNode::new(project, file, expr.syntax().clone()),
          diagnostics,
        );
      }
      return;
    }
    Either::Right(node) => node,
  };
  // Check that reference-style links ([text][label] / [label][]) resolve to a definition
  let node = match MdReferenceLink::cast_or_recover(node) {
    Either::Left(reference_link) => {
      let project_node = ProjectRedNode::new(project, file, reference_link.syntax().clone());
      if referee(db, project_node).value(db).value.is_none() {
        let (start, end) = reference_link.syntax().trimmed_range();
        diagnostics.push(
          TdDiagnosticKind::UnresolvedLinkReference {
            label: reference_link.label().to_string(),
          }
          .into_error(start, end),
        );
      }
      return;
    }
    Either::Right(node) => node,
  };
  // Flag duplicate [label]: url definitions (first definition wins in file scope)
  if node.kind() == SyntaxKind::MdLinkReferenceDefinition {
    check_duplicate_link_reference_definition(db, project, file, &node, diagnostics);
    return;
  }
  for child in node.children() {
    collect_unresolved_in_md_body(db, project, file, child, diagnostics);
  }
}

// Emit a diagnostic if a [label]: url definition shadows an earlier one in the same file
fn check_duplicate_link_reference_definition(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
  diagnostics: &mut Vec<TdDiagnostic>,
) {
  let Some(definition) = MdLinkReferenceDefinition::cast(node.clone()) else {
    return;
  };
  let Some(label_node) = definition.label_node() else {
    return;
  };
  let Some(label) = definition.label() else {
    return;
  };
  let file_scope = scope(db, ProjectRedNode::new(project, file, node.clone()));
  let scope_members = members(db, file_scope).value(db).members.clone();
  let Some(symbol) = scope_members.get(&IStr::new(&format!("@link_ref:{label}"))) else {
    return;
  };
  if let SymbolKind::DocumentReferenceLink(_, _, first_definition, _) =
    symbol.value(db).kind.clone()
    && first_definition.node.start_offset() != node.start_offset()
  {
    let (start, end) = label_node.trimmed_range();
    diagnostics.push(
      TdDiagnosticKind::DuplicateLinkReference {
        label: label.to_string(),
      }
      .into_error(start, end),
    );
  }
}

// Check that each _imports path resolves to an existing file
fn check_imports(
  db: &TypedownDatabase,
  mapping_node: ProjectRedNode,
  imports_node: ProjectRedNode,
  diagnostics: &mut Vec<TdDiagnostic>,
) {
  let Some(entries) = imports_node.mapping_entries() else {
    return;
  };
  let project = mapping_node.project;
  let root_dir = get_vault_config(db, project).value(db).root_dir.clone();
  let source_file_dir = mapping_node
    .file
    .value(db)
    .handle
    .path()
    .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
    .unwrap_or_else(|| root_dir.clone());

  for (_, path_node) in entries {
    let Some(path) =
      StringLit::cast(path_node.node.clone()).and_then(|string| string.plain_value())
    else {
      continue;
    };
    let (start, len) = path_node.node.trimmed_range();
    let path_str = path.as_str();
    if !path_str.starts_with('/') && !path_str.starts_with("./") && !path_str.starts_with("../") {
      diagnostics.push(
        TdDiagnosticKind::InvalidImportPath {
          path: path.into_string(),
        }
        .into_error(start, start + len),
      );
      continue;
    }
    let Some(target_path) = resolve_fref_path(path_str, &source_file_dir, &root_dir) else {
      continue;
    };
    if !project.value(db).files.contains_key(&target_path) {
      diagnostics.push(
        TdDiagnosticKind::UnresolvedImport {
          path: path.into_string(),
        }
        .into_error(start, start + len),
      );
    }
  }
}

#[cfg(test)]
mod tests;
