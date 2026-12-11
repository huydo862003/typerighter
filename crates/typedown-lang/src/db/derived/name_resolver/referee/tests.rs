use crate::db::derived::name_resolver::referee::referee;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::{ProjectRedNode, SymbolKind};
use crate::syntax::ast::{AstNode, CallExpr, IdentLit};
use crate::syntax::parse::tests::utils::parse;
use crate::syntax::red::RedNode;
use crate::tests::utils::fixture::load_vault_fixture;

// walk the tree depth-first to find the first CallExpr node
fn find_call_node(node: &RedNode) -> Option<RedNode> {
  if CallExpr::cast(node.clone()).is_some() {
    return Some(node.clone());
  }
  for child in node.children() {
    if let Some(found) = find_call_node(&child) {
      return Some(found);
    }
  }
  None
}

// walk the tree depth-first to find the first IdentLit matching target_name
fn find_ident_node(node: &RedNode, target_name: &str) -> Option<RedNode> {
  if let Some(ident) = IdentLit::cast(node.clone())
    && ident.value().as_deref() == Some(target_name)
  {
    return Some(node.clone());
  }
  for child in node.children() {
    if let Some(found) = find_ident_node(&child, target_name) {
      return Some(found);
    }
  }
  None
}

/* fref resolution */

// fref("path.td") resolves to the target file's resource symbol
#[test]
fn fref_resolves_to_target_resource_symbol() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "with_fref.td");
  let root = parse_file(&db, project, file)
    .value(&db)
    .ast
    .clone()
    .node
    .clone();
  let call_node = find_call_node(&root).expect("should find fref call in AST");
  let project_node = ProjectRedNode::new(project, file, call_node);
  let resolved = referee(&db, project_node);
  let symbol = resolved
    .value(&db)
    .value
    .expect("fref should resolve to a symbol");
  assert!(
    matches!(
      symbol.value(&db).kind.clone(),
      SymbolKind::UserDefinedResource(..)
    ),
    "fref target should be a resource"
  );
  assert_eq!(symbol.name(&db), "valid_person");
}

// fref("./peer.td") from subdir/ resolves relative to the source file, not vault root
#[test]
fn fref_relative_path_resolves_from_source_file_directory() {
  let (db, project, source_file) =
    load_vault_fixture("evaluate/my_vault", "subdir/relative_fref.td");
  let root = parse_file(&db, project, source_file)
    .value(&db)
    .ast
    .clone()
    .node
    .clone();
  let call_node = find_call_node(&root).expect("should find fref call in AST");
  let project_node = ProjectRedNode::new(project, source_file, call_node);
  let resolved = referee(&db, project_node);
  let symbol = resolved
    .value(&db)
    .value
    .expect(r#"fref("./peer.td") from subdir/ should resolve to subdir/peer.td"#);
  assert_eq!(
    symbol.name(&db),
    "peer",
    "resolved symbol should be subdir/peer.td, not vault-root peer.td"
  );
}

// fref("nonexistent.td") resolves to None when the target file does not exist
#[test]
fn fref_with_nonexistent_path_resolves_to_none() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "with_fref.td");
  let (root, _) = parse(
    r#"---
value: fref("./nonexistent.td")
---"#,
  );
  let red_root = RedNode::new_root(root.as_node().unwrap().clone());
  let call_node = find_call_node(&red_root).expect("should find fref call");
  let project_node = ProjectRedNode::new(project, file, call_node);
  let resolved = referee(&db, project_node);
  assert!(
    resolved.value(&db).value.is_none(),
    "nonexistent path should not resolve"
  );
}

/* closure param resolution */

#[test]
fn referee_resolves_closure_param() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let (root, _) = parse(
    r#"---
fn: (a, b) -> a + b
---"#,
  );
  let red_root = RedNode::new_root(root.as_node().unwrap().clone());

  let a_node = find_ident_node(&red_root, "a").expect("should find ident 'a'");
  let project_node_a = ProjectRedNode::new(project, file, a_node);
  let resolved_a = referee(&db, project_node_a)
    .value(&db)
    .value
    .expect("a should resolve");
  assert_eq!(resolved_a.name(&db), "a");
  assert!(matches!(
    resolved_a.value(&db).kind.clone(),
    SymbolKind::FuncParam(..)
  ));

  let b_node = find_ident_node(&red_root, "b").expect("should find ident 'b'");
  let project_node_b = ProjectRedNode::new(project, file, b_node);
  let resolved_b = referee(&db, project_node_b)
    .value(&db)
    .value
    .expect("b should resolve");
  assert_eq!(resolved_b.name(&db), "b");
  assert!(matches!(
    resolved_b.value(&db).kind.clone(),
    SymbolKind::FuncParam(..)
  ));
}

#[test]
fn referee_resolves_nested_closure_outer_param() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let (root, _) = parse(
    r#"---
fn: (a) -> (b) -> a + b
---"#,
  );
  let red_root = RedNode::new_root(root.as_node().unwrap().clone());

  let a_node = find_ident_node(&red_root, "a").expect("should find ident 'a'");
  let project_node_a = ProjectRedNode::new(project, file, a_node);
  let resolved_a = referee(&db, project_node_a)
    .value(&db)
    .value
    .expect("a should resolve");
  assert_eq!(resolved_a.name(&db), "a");
  assert!(matches!(
    resolved_a.value(&db).kind.clone(),
    SymbolKind::FuncParam(..)
  ));
}

#[test]
fn referee_unresolved_ident_in_closure_returns_none() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let (root, _) = parse(
    r#"---
fn: (a) -> a + unknown_var
---"#,
  );
  let red_root = RedNode::new_root(root.as_node().unwrap().clone());
  let unknown_node = find_ident_node(&red_root, "unknown_var").expect("should find 'unknown_var'");
  let project_node = ProjectRedNode::new(project, file, unknown_node);
  let resolved = referee(&db, project_node);
  assert!(
    resolved.value(&db).value.is_none(),
    "unknown_var in closure should resolve to None"
  );
}

#[test]
fn referee_on_file_root_node_returns_none() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let project_node = parse_file(&db, project, file).value(&db).ast.clone();
  let resolved = referee(&db, project_node);
  assert!(resolved.value(&db).value.is_none());
}
