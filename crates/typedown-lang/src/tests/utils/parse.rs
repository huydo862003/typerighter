use std::cell::RefCell;
use std::rc::Rc;

use crate::syntax::diagnostic::TdDiagnostic;
use typedown_types::string_stream::StringStream;

use crate::syntax::green::{GreenNode, cache::Cache};
use crate::syntax::parse::ctx::{ParseCtx, ParseResult};

pub fn parse(input: &str) -> (GreenNode, Vec<TdDiagnostic>) {
  let stream = StringStream::new(input);
  let cache = Rc::new(RefCell::new(Cache::new()));
  let ctx = ParseCtx::new(stream, cache);
  let ParseResult { diagnostics, ast } = ctx.parse();
  (ast, diagnostics)
}

// Parse a bare YAML file (no --- delimiters, EOF-terminated)
pub fn parse_yaml_document(input: &str) -> (GreenNode, Vec<TdDiagnostic>) {
  let stream = StringStream::new(input);
  let cache = Rc::new(RefCell::new(Cache::new()));
  let ctx = ParseCtx::new(stream, cache);
  let ParseResult { diagnostics, ast } = ctx.parse_yaml_document();
  (ast, diagnostics)
}

/// Render a green tree in multiline lisp format
pub fn render_tree(node: &GreenNode) -> String {
  fn render_tree_inner(node: &GreenNode, indent: usize) -> String {
    let pad = "  ".repeat(indent);
    if node.is_token() {
      let token = node.as_token().unwrap();
      let text: String = token.chars().collect();
      format!("{}{:?}", pad, text)
    } else {
      let node = node.as_node().unwrap();
      let children = node.children();
      if children.is_empty() {
        format!("{}({:?})", pad, node.kind())
      } else {
        let inner: Vec<String> = children
          .iter()
          .map(|child| render_tree_inner(child, indent + 1))
          .collect();
        format!("{}({:?}\n{})", pad, node.kind(), inner.join("\n"))
      }
    }
  }

  render_tree_inner(node, 0)
}

/// Collect `.td` and `typedown.yaml`/`typedown.yml` files under `dir`, skipping `node_modules` and `.typedown`
pub fn collect_project_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
  for entry in std::fs::read_dir(dir).unwrap().flatten() {
    let path = entry.path();
    let name = path
      .file_name()
      .and_then(|name| name.to_str())
      .unwrap_or("");
    if name == "node_modules" || name == ".typedown" {
      continue;
    }
    if path.is_dir() {
      collect_project_files(&path, out);
    } else {
      let extension = path.extension().and_then(|extension| extension.to_str());
      let name = path.file_name().and_then(|name| name.to_str());
      if extension == Some("td") || matches!(name, Some("typedown.yaml") | Some("typedown.yml")) {
        out.push(path);
      }
    }
  }
}
