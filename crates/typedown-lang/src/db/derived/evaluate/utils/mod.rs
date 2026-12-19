use std::collections::BTreeMap;

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_node::evaluate_node;
use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::evaluate::evaluate_typ::{evaluate_typ, resolve_property_descriptor};
use crate::db::derived::get_builtin_typs::{get_never_typ, get_null_typ, get_sum_typ};
use crate::db::derived::get_vault_config::get_vault_config;
use crate::db::derived::icon::{ICON_ENTRIES, get_icon_module_typ};
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::derived::name_resolver::referee::referee;
use crate::db::derived::typechecker::actual_node_typ::actual_node_typ;
use crate::db::types::File;
use crate::db::types::{
  BuiltinGlobalKind, BuiltinMacroKind, FuncKind, LazyTyp, Project, ProjectRedNode,
  PropertyDescriptor, RuntimeScope, SymbolKind, TdBoolObj, TdDictObj, TdFuncObj, TdFuncTyp,
  TdIconObj, TdListObj, TdMathObj, TdNullObj, TdNumberObj, TdObjEnum, TdProductObj, TdProductTyp,
  TdRuntimeObj, TdSchemaObj, TdSchemaTyp, TdStaticTyp, TdStringObj, TdTypEnum, TdVaultObj,
};
use crate::db::utils::resolve_fref_path;
use crate::syntax::ast::{
  AstNode, BinaryExpr, CallExpr, ClosureExpr, DictLit, Expr, IdentLit, IndexExpr, InterpFragment,
  ListLit, MathLit, MdBody, NumberLit, PostfixExpr, PrefixExpr, SourceFile, StringLit,
  YamlFrontmatter, YamlMapping, YamlOpKind, YamlSequence,
};
use crate::syntax::diagnostic::*;
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;
use typedown_types::either::Either;

pub(crate) fn construct_from_node<'db>(
  db: &'db TypedownDatabase,
  project_node: ProjectRedNode,
  runtime_scope: RuntimeScope<'db>,
  diagnostics: &mut Vec<TdDiagnostic>,
) -> Option<TdObjEnum<'db>> {
  let project = project_node.project;
  let file = project_node.file;

  let expr = match Expr::cast(project_node.node.clone()) {
    Some(expr) => expr,
    None => {
      // Non-Expr root nodes (SourceFile/YamlFrontmatter) - fall through to mapping/construct
      return construct_from_non_expr(db, project_node, runtime_scope, diagnostics);
    }
  };

  match expr {
    Expr::IdentLit(ident) => construct_from_ident(db, ident, project_node, runtime_scope),
    // Tag: the tag is a type hint, evaluate the inner value
    // Tags are parsed as PrefixExpr (not BinaryExpr) because `!tag` is a prefix op
    Expr::PrefixExpr(ref prefix)
      if prefix
        .op()
        .and_then(|op| op.kind())
        .is_some_and(|key| matches!(key, YamlOpKind::Tag(_))) =>
    {
      if let Some(inner) = prefix.expr() {
        let inner_node = ProjectRedNode::new(project, file, inner.syntax().clone());
        let result = evaluate_node(db, inner_node, runtime_scope).get();
        return result.value(db).value.clone();
      }
      None
    }
    // Field access: obj.field
    Expr::BinaryExpr(ref binary)
      if binary
        .op()
        .and_then(|op| op.kind())
        .is_some_and(|key| matches!(key, YamlOpKind::Dot)) =>
    {
      if let Some(right) = binary.right()
        && let Some(field_ident) = IdentLit::cast(right.syntax().clone())
        && let Some(field_name) = field_ident.value()
      {
        let left = binary.left()?;
        let left_node = ProjectRedNode::new(project, file, left.syntax().clone());
        let left_result = evaluate_node(db, left_node, runtime_scope).get();
        let this = left_result.value(db).value.clone()?;
        return this.lookup_field(db, &field_name);
      }
      None
    }
    Expr::BinaryExpr(binary) => evaluate_binary(db, binary, project, file, runtime_scope),
    Expr::PrefixExpr(prefix) => evaluate_prefix(db, prefix, project, file, runtime_scope),
    Expr::PostfixExpr(postfix) => evaluate_postfix(db, postfix, project, file, runtime_scope),
    Expr::IndexExpr(index) => evaluate_index(db, index, project, file, runtime_scope, diagnostics),
    Expr::CallExpr(call) => construct_from_call(db, call, project_node, runtime_scope),
    Expr::ClosureExpr(ref closure) => {
      construct_from_closure(db, closure, project_node, runtime_scope)
    }
    // Mapping nodes
    Expr::YamlMapping(mapping) => construct_from_mapping_expr(
      db,
      project_node,
      mapping_entries_from_yaml_mapping(mapping, project, file),
      diagnostics,
    ),
    Expr::DictLit(dict) => construct_from_mapping_expr(
      db,
      project_node,
      mapping_entries_from_dict_lit(dict, project, file),
      diagnostics,
    ),
    // Sequence nodes
    Expr::YamlSequence(sequence) => construct_from_sequence(
      db,
      sequence,
      project,
      file,
      project_node,
      runtime_scope,
      diagnostics,
    ),
    Expr::ListLit(list) => construct_from_list(
      db,
      list,
      project,
      file,
      project_node,
      runtime_scope,
      diagnostics,
    ),
    // String / interpolated
    Expr::StringLit(string_lit) => construct_from_string_lit(
      db,
      string_lit,
      project,
      file,
      project_node,
      runtime_scope,
      diagnostics,
    ),
    Expr::NumberLit(number) => construct_from_number(db, number, project_node, diagnostics),
    Expr::MathLit(math) => construct_from_math(db, math, project_node, diagnostics),
    Expr::ParenExpr(paren) => {
      let inner = paren.expr()?;
      let inner_node = ProjectRedNode::new(project, file, inner.syntax().clone());
      construct_from_node(db, inner_node, runtime_scope, diagnostics)
    }
    Expr::CodeLit(_) => None,
  }
}

fn construct_from_non_expr<'db>(
  db: &'db TypedownDatabase,
  project_node: ProjectRedNode,
  runtime_scope: RuntimeScope<'db>,
  diagnostics: &mut Vec<TdDiagnostic>,
) -> Option<TdObjEnum<'db>> {
  let project = project_node.project;
  let file = project_node.file;
  let node = project_node.node.clone();

  // SourceFile: descend to the frontmatter mapping, or return empty product for body-only files
  let node = match SourceFile::cast_or_recover(node) {
    Either::Left(source_file) => {
      if let Some(frontmatter) = source_file.frontmatter()
        && let Some(mapping) = frontmatter.mapping()
      {
        let mapping_node = ProjectRedNode::new(project, file, mapping.syntax().clone());
        let mut entries = mapping_entries_from_yaml_mapping(mapping, project, file);
        if let Some(body) = source_file.body() {
          let content_node = ProjectRedNode::new(project, file, body.syntax().clone());
          entries.push(("_content".to_string(), content_node));
        }
        return construct_from_mapping_expr(db, mapping_node, entries, diagnostics);
      }
      return Some(
        TdProductObj::new(
          db,
          TdProductTyp::new(db, None, BTreeMap::new()).into(),
          None,
          BTreeMap::new(),
          BTreeMap::new(),
        )
        .into(),
      );
    }
    Either::Right(node) => node,
  };
  // MdBody: evaluate as a plain string (markdown body text)
  let node = match MdBody::cast_or_recover(node) {
    Either::Left(_) => {
      let text = evaluate_markdown_text(db, project_node.clone(), runtime_scope);
      return Some(TdStringObj::new(db, text).into());
    }
    Either::Right(node) => node,
  };
  // YamlFrontmatter: descend to the mapping
  if let Some(frontmatter) = YamlFrontmatter::cast(node) {
    if let Some(mapping) = frontmatter.mapping() {
      let mapping_node = ProjectRedNode::new(project, file, mapping.syntax().clone());
      return construct_from_mapping_expr(
        db,
        mapping_node,
        mapping_entries_from_yaml_mapping(mapping, project, file),
        diagnostics,
      );
    }
    return None;
  }
  None
}

fn construct_from_ident<'db>(
  db: &'db TypedownDatabase,
  ident: IdentLit,
  project_node: ProjectRedNode,
  runtime_scope: RuntimeScope<'db>,
) -> Option<TdObjEnum<'db>> {
  let name = ident.value().unwrap_or_default();
  if name == "null" {
    return Some(TdNullObj::get(db).into());
  }
  if name == "true" {
    return Some(TdBoolObj::new(db, true).into());
  }
  if name == "false" {
    return Some(TdBoolObj::new(db, false).into());
  }
  // Check runtime scope first (for closure params)
  if let Some(obj) = runtime_scope.lookup(db, &name) {
    return Some(obj);
  }
  let project = project_node.project;
  let resolved = referee(db, project_node).get();
  if let Some(symbol) = resolved.value(db).value {
    match symbol.value(db).kind {
      SymbolKind::BuiltinGlobal(kind) => {
        return match kind {
          BuiltinGlobalKind::Vault => Some(TdVaultObj::new(db, project).into()),
          BuiltinGlobalKind::Icon => {
            let mut fields = BTreeMap::new();
            for entry in ICON_ENTRIES {
              let obj = TdIconObj::new(db, entry.name.to_string(), entry.lucide_name.to_string());
              fields.insert(entry.name.to_string(), Either::Right(obj.into()));
            }
            let module_typ = get_icon_module_typ(db).get().into();
            Some(TdProductObj::new(db, module_typ, None, BTreeMap::new(), fields).into())
          }
        };
      }
      SymbolKind::UserDefinedSchema(_, _) | SymbolKind::BuiltinSchema(_) => {
        return evaluate_typ(db, symbol)
          .get()
          .value(db)
          .typ
          .clone()
          .map(TdObjEnum::from);
      }
      SymbolKind::UserDefinedResource(_, _) => {
        let resource = evaluate_resource(db, symbol).get();
        return resource.value(db).value.clone();
      }
      _ => {}
    }
  }
  None
}

fn construct_from_call<'db>(
  db: &'db TypedownDatabase,
  call: CallExpr,
  call_project_node: ProjectRedNode,
  runtime_scope: RuntimeScope<'db>,
) -> Option<TdObjEnum<'db>> {
  let project = call_project_node.project;
  let file = call_project_node.file;
  let callee_expr = call.callee()?;

  // Method call: obj.method(args) - callee is a BinaryExpr with `.` op
  if let Expr::BinaryExpr(ref callee_binary) = callee_expr
    && callee_binary
      .op()
      .and_then(|op| op.kind())
      .is_some_and(|key| matches!(key, YamlOpKind::Dot))
    && let Some(right) = callee_binary.right()
    && let Some(method_ident) = IdentLit::cast(right.syntax().clone())
    && let Some(method_name) = method_ident.value()
  {
    let left = callee_binary.left()?;
    let left_node = ProjectRedNode::new(project, file, left.syntax().clone());
    let left_result = evaluate_node(db, left_node, runtime_scope).get();
    let this = left_result.value(db).value.clone()?;
    let func_obj = this.lookup_method(db, &method_name)?;
    let mut arg_objs: Vec<_> = call
      .args()
      .into_iter()
      .filter_map(|arg| {
        let arg_node = ProjectRedNode::new(project, file, arg.syntax().clone());
        evaluate_node(db, arg_node, runtime_scope)
          .get()
          .value(db)
          .value
          .clone()
      })
      .collect();
    let func_typ = func_obj.get_typ(db);
    if let TdTypEnum::TdFuncTyp(func_typ) = func_typ {
      let param_count = func_typ.value(db).signature.value(db).params.len();
      while arg_objs.len() < param_count {
        arg_objs.push(TdNullObj::get(db).into());
      }
    }
    let scope = runtime_scope.value(db).scope;
    let call_project = scope.project(db);
    return func_obj.call(db, call_project, Some(this), arg_objs).ok();
  }

  // Macro calls: fref and similar
  let callee_node = ProjectRedNode::new(project, file, callee_expr.syntax().clone());
  let resolved = referee(db, callee_node.clone()).get();
  if let Some(symbol) = resolved.value(db).value
    && let SymbolKind::BuiltinMacro(kind) = symbol.value(db).kind
  {
    let args: Vec<_> = call
      .args()
      .into_iter()
      .map(|arg| ProjectRedNode::new(project, file, arg.syntax().clone()))
      .collect();
    return construct_macro(db, kind, args);
  }

  // Plain function call: evaluate callee, call via protocol
  let callee_obj = evaluate_node(db, callee_node, runtime_scope)
    .get()
    .value(db)
    .value
    .clone()?;
  let mut arg_objs: Vec<_> = call
    .args()
    .into_iter()
    .filter_map(|arg| {
      let arg_node = ProjectRedNode::new(project, file, arg.syntax().clone());
      evaluate_node(db, arg_node, runtime_scope)
        .get()
        .value(db)
        .value
        .clone()
    })
    .collect();
  let callee_typ = callee_obj.get_typ(db);
  if let TdTypEnum::TdFuncTyp(func_typ) = callee_typ {
    let param_count = func_typ.value(db).signature.value(db).params.len();
    while arg_objs.len() < param_count {
      arg_objs.push(TdNullObj::get(db).into());
    }
  }
  let scope = runtime_scope.value(db).scope;
  let call_project = scope.project(db);
  callee_obj.call(db, call_project, None, arg_objs).ok()
}

fn construct_from_closure<'db>(
  db: &'db TypedownDatabase,
  closure: &ClosureExpr,
  project_node: ProjectRedNode,
  runtime_scope: RuntimeScope<'db>,
) -> Option<TdObjEnum<'db>> {
  let param_count = match closure.params() {
    Some(Either::Left(param_list)) => param_list.params().count(),
    Some(Either::Right(_)) => 1,
    None => 0,
  };
  let func_typ = match actual_node_typ(db, project_node.clone())
    .get()
    .value(db)
    .typ
  {
    Some(TdTypEnum::TdFuncTyp(func)) => func,
    _ => {
      let never: TdTypEnum = get_never_typ(db).get().into();
      let param_typs = vec![never.clone(); param_count];
      TdFuncTyp::get(db, param_typs, never)
    }
  };
  let func_obj = TdFuncObj::new(
    db,
    "<closure>".to_string(),
    func_typ.value(db).signature,
    FuncKind::UserDefined(project_node, runtime_scope),
  );
  Some(func_obj.into())
}

fn construct_from_mapping_expr<'db>(
  db: &'db TypedownDatabase,
  mapping_project_node: ProjectRedNode,
  entries: Vec<(String, ProjectRedNode)>,
  diagnostics: &mut Vec<TdDiagnostic>,
) -> Option<TdObjEnum<'db>> {
  let typ_result = actual_node_typ(db, mapping_project_node.clone()).get();
  if typ_result
    .value(db)
    .typ
    .clone()
    .is_some_and(|typ| typ.is_td_product_typ())
  {
    let mut builtins = BTreeMap::new();
    let mut fields = BTreeMap::new();
    for (key, value_node) in entries {
      if key.starts_with('_') {
        builtins.insert(key, Either::Left(value_node));
      } else {
        fields.insert(key, Either::Left(value_node));
      }
    }
    let product_typ = typ_result.value(db).typ.clone().unwrap();
    return Some(TdProductObj::new(db, product_typ, None, builtins, fields).into());
  }

  let raw_typ = typ_result.value(db).typ.clone()?;
  let typ = match raw_typ.runtime_typ(db) {
    Some(typ) => typ,
    None => {
      let (start, len) = mapping_project_node.node.trimmed_range();
      diagnostics.push(
        TdDiagnosticKind::NotConstructible {
          typ_name: raw_typ.display_name(db),
        }
        .into_error(start, start + len),
      );
      return None;
    }
  };
  evaluate_mapping(db, &typ, entries)
}

fn construct_from_sequence<'db>(
  db: &'db TypedownDatabase,
  seq: YamlSequence,
  project: Project,
  file: File,
  project_node: ProjectRedNode,
  runtime_scope: RuntimeScope<'db>,
  diagnostics: &mut Vec<TdDiagnostic>,
) -> Option<TdObjEnum<'db>> {
  let items: Vec<_> = seq
    .values()
    .map(|value| ProjectRedNode::new(project, file, value.syntax().clone()))
    .collect();
  construct_sequence_items(db, items, project_node, runtime_scope, diagnostics)
}

fn construct_from_list<'db>(
  db: &'db TypedownDatabase,
  list: ListLit,
  project: Project,
  file: File,
  project_node: ProjectRedNode,
  runtime_scope: RuntimeScope<'db>,
  diagnostics: &mut Vec<TdDiagnostic>,
) -> Option<TdObjEnum<'db>> {
  let items: Vec<_> = list
    .items()
    .filter_map(|item| item.value())
    .map(|value| ProjectRedNode::new(project, file, value.syntax().clone()))
    .collect();
  construct_sequence_items(db, items, project_node, runtime_scope, diagnostics)
}

fn construct_sequence_items<'db>(
  db: &'db TypedownDatabase,
  items: Vec<ProjectRedNode>,
  project_node: ProjectRedNode,
  runtime_scope: RuntimeScope<'db>,
  diagnostics: &mut Vec<TdDiagnostic>,
) -> Option<TdObjEnum<'db>> {
  let typ_result = actual_node_typ(db, project_node.clone()).get();
  let raw_typ = typ_result.value(db).typ.clone()?;
  let typ = match raw_typ.runtime_typ(db) {
    Some(typ) => typ,
    None => {
      let (start, len) = project_node.node.trimmed_range();
      diagnostics.push(
        TdDiagnosticKind::NotConstructible {
          typ_name: raw_typ.display_name(db),
        }
        .into_error(start, start + len),
      );
      return None;
    }
  };
  if typ.is_td_list_typ() {
    let list_items = items.into_iter().map(Either::Left).collect();
    return Some(TdListObj::new(db, list_items).into());
  }
  let args: Vec<_> = items
    .into_iter()
    .filter_map(|item| {
      evaluate_node(db, item, runtime_scope)
        .get()
        .value(db)
        .value
        .clone()
    })
    .collect();
  typ.construct(db, project_node.project, args)
}

fn construct_from_string_lit<'db>(
  db: &'db TypedownDatabase,
  string_lit: StringLit,
  project: Project,
  file: File,
  project_node: ProjectRedNode,
  runtime_scope: RuntimeScope<'db>,
  diagnostics: &mut Vec<TdDiagnostic>,
) -> Option<TdObjEnum<'db>> {
  let typ_result = actual_node_typ(db, project_node.clone()).get();
  let raw_typ = typ_result.value(db).typ.clone()?;
  let typ = match raw_typ.runtime_typ(db) {
    Some(typ) => typ,
    None => {
      let (start, len) = project_node.node.trimmed_range();
      diagnostics.push(
        TdDiagnosticKind::NotConstructible {
          typ_name: raw_typ.display_name(db),
        }
        .into_error(start, start + len),
      );
      return None;
    }
  };
  if string_lit.is_interpolated() {
    let obj = evaluate_interpolated(db, runtime_scope, string_lit, project, file)?;
    typ.construct(db, project, vec![obj])
  } else {
    // A string containing only a math literal (e.g. "$E = mc^2$") evaluates as TdMathObj
    let children: Vec<_> = project_node.node.children().collect();
    let has_text = children.iter().any(|child| {
      matches!(
        child.kind(),
        SyntaxKind::DqStrContent | SyntaxKind::SqStrContent
      ) && !child.text().trim().is_empty()
    });
    if !has_text
      && let Some(math_node) = children
        .iter()
        .find_map(|child| MathLit::cast(child.clone()))
      && let Some(value) = math_node.value()
    {
      return typ.construct(db, project, vec![TdMathObj::new(db, value).into()]);
    }
    let text: String = string_lit
      .fragments()
      .filter_map(|fragment| match fragment {
        Either::Left(string) => Some(string),
        _ => None,
      })
      .collect::<String>();
    typ.construct(db, project, vec![TdStringObj::new(db, text).into()])
  }
}

fn construct_from_number<'db>(
  db: &'db TypedownDatabase,
  num: NumberLit,
  project_node: ProjectRedNode,
  diagnostics: &mut Vec<TdDiagnostic>,
) -> Option<TdObjEnum<'db>> {
  let value = num.value()?;
  let typ_result = actual_node_typ(db, project_node.clone()).get();
  let raw_typ = typ_result.value(db).typ.clone()?;
  let typ = match raw_typ.runtime_typ(db) {
    Some(typ) => typ,
    None => {
      let (start, len) = project_node.node.trimmed_range();
      diagnostics.push(
        TdDiagnosticKind::NotConstructible {
          typ_name: raw_typ.display_name(db),
        }
        .into_error(start, start + len),
      );
      return None;
    }
  };
  typ.construct(
    db,
    project_node.project,
    vec![TdNumberObj::new(db, value).into()],
  )
}

fn construct_from_math<'db>(
  db: &'db TypedownDatabase,
  math: MathLit,
  project_node: ProjectRedNode,
  diagnostics: &mut Vec<TdDiagnostic>,
) -> Option<TdObjEnum<'db>> {
  let value = math.value()?;
  let typ_result = actual_node_typ(db, project_node.clone()).get();
  let raw_typ = typ_result.value(db).typ.clone()?;
  let typ = match raw_typ.runtime_typ(db) {
    Some(typ) => typ,
    None => {
      let (start, len) = project_node.node.trimmed_range();
      diagnostics.push(
        TdDiagnosticKind::NotConstructible {
          typ_name: raw_typ.display_name(db),
        }
        .into_error(start, start + len),
      );
      return None;
    }
  };
  typ.construct(
    db,
    project_node.project,
    vec![TdMathObj::new(db, value).into()],
  )
}

fn evaluate_prefix<'db>(
  db: &'db TypedownDatabase,
  prefix: PrefixExpr,
  project: Project,
  file: File,
  runtime_scope: RuntimeScope<'db>,
) -> Option<TdObjEnum<'db>> {
  let op = prefix.op()?.kind()?;
  let op_string = match &op {
    YamlOpKind::Minus => "-",
    YamlOpKind::Plus => "+",
    YamlOpKind::Tilde => "~",
    _ => return None,
  };
  let operand_expr = prefix.expr()?;
  let operand_node = ProjectRedNode::new(project, file, operand_expr.syntax().clone());
  let operand_obj = evaluate_node(db, operand_node, runtime_scope)
    .get()
    .value(db)
    .value
    .clone()
    .clone()?;
  match op_string {
    "-" | "+" => {
      let number = operand_obj.as_td_number_obj()?;
      let number_val = number.value(db).value;
      let result = if op_string == "-" {
        -number_val
      } else {
        number_val
      };
      Some(TdNumberObj::new(db, result).into())
    }
    "~" => {
      let is_falsy = operand_obj
        .as_td_bool_obj()
        .is_some_and(|bool_obj| !bool_obj.value(db).value);
      Some(TdBoolObj::new(db, is_falsy).into())
    }
    _ => None,
  }
}

fn evaluate_postfix<'db>(
  db: &'db TypedownDatabase,
  postfix: PostfixExpr,
  project: Project,
  file: File,
  runtime_scope: RuntimeScope<'db>,
) -> Option<TdObjEnum<'db>> {
  let op = postfix.op()?.kind()?;
  if !matches!(op, YamlOpKind::Not) {
    // `?` is represented by YamlOp::Not in the AST? Let me handle it by op text
    // Actually check what ? postfix maps to
    return None;
  }
  let operand_expr = postfix.expr()?;
  let operand_node = ProjectRedNode::new(project, file, operand_expr.syntax().clone());
  let inner = evaluate_node(db, operand_node, runtime_scope)
    .get()
    .value(db)
    .value
    .clone()
    .clone()?;
  let inner_typ = inner.into_td_typ_obj().ok()?;
  Some(
    get_sum_typ(
      db,
      vec![
        LazyTyp::eager(inner_typ),
        LazyTyp::eager(get_null_typ(db).get().into()),
      ],
    )
    .get()
    .into(),
  )
}

fn evaluate_binary<'db>(
  db: &'db TypedownDatabase,
  binary: BinaryExpr,
  project: Project,
  file: File,
  runtime_scope: RuntimeScope<'db>,
) -> Option<TdObjEnum<'db>> {
  let op_kind = binary.op()?.kind()?;
  let op_string = yaml_op_to_str(&op_kind)?;

  let left_expr = binary.left()?;
  let right_expr = binary.right()?;

  let left_node = ProjectRedNode::new(project, file, left_expr.syntax().clone());
  let right_node = ProjectRedNode::new(project, file, right_expr.syntax().clone());

  let left_obj = evaluate_node(db, left_node, runtime_scope)
    .get()
    .value(db)
    .value
    .clone()?;
  let right_obj = evaluate_node(db, right_node, runtime_scope)
    .get()
    .value(db)
    .value
    .clone()?;

  match op_string {
    "+" | "-" | "*" | "/" | "%" | "**" => {
      let left_number = left_obj.as_td_number_obj()?;
      let right_number = right_obj.as_td_number_obj()?;

      let left_val = left_number.value(db).value;
      let right_val = right_number.value(db).value;

      let result = match op_string {
        "+" => left_val + right_val,
        "-" => left_val - right_val,
        "*" => left_val * right_val,
        "/" => left_val / right_val,
        "%" => left_val % right_val,
        "**" => left_val.powf(right_val),
        _ => unreachable!(),
      };
      Some(TdNumberObj::new(db, result).into())
    }
    "==" | "!=" | "<" | ">" | "<=" | ">=" => {
      let result = compare_objects(db, op_string, &left_obj, &right_obj);
      Some(TdBoolObj::new(db, result).into())
    }
    "&&" | "||" => {
      let left_bool = left_obj.as_td_bool_obj()?;
      let right_bool = right_obj.as_td_bool_obj()?;

      let result = match op_string {
        "&&" => left_bool.value(db).value && right_bool.value(db).value,
        "||" => left_bool.value(db).value || right_bool.value(db).value,
        _ => unreachable!(),
      };
      Some(TdBoolObj::new(db, result).into())
    }
    _ => None,
  }
}

fn yaml_op_to_str(op: &YamlOpKind) -> Option<&'static str> {
  Some(match op {
    YamlOpKind::Plus => "+",
    YamlOpKind::Minus => "-",
    YamlOpKind::Mul => "*",
    YamlOpKind::Div => "/",
    YamlOpKind::Mod => "%",
    YamlOpKind::Pow => "**",
    YamlOpKind::Eq => "==",
    YamlOpKind::NotEq => "!=",
    YamlOpKind::Lt => "<",
    YamlOpKind::Gt => ">",
    YamlOpKind::LtEq => "<=",
    YamlOpKind::GtEq => ">=",
    YamlOpKind::And => "&&",
    YamlOpKind::Or => "||",
    _ => return None,
  })
}

fn compare_objects<'db>(
  db: &'db TypedownDatabase,
  op: &str,
  left: &TdObjEnum<'db>,
  right: &TdObjEnum<'db>,
) -> bool {
  match op {
    "==" => TdRuntimeObj::eq(left, db, right),
    "!=" => !TdRuntimeObj::eq(left, db, right),
    "<" => left.lt(db, right),
    ">" => left.gt(db, right),
    "<=" => left.le(db, right),
    ">=" => left.ge(db, right),
    _ => false,
  }
}

fn evaluate_index<'db>(
  db: &'db TypedownDatabase,
  index: IndexExpr,
  project: Project,
  file: File,
  runtime_scope: RuntimeScope<'db>,
  diagnostics: &mut Vec<TdDiagnostic>,
) -> Option<TdObjEnum<'db>> {
  let indices = index.indices();
  if indices.len() != 1 {
    return None;
  }

  let index_expr_node = &indices[0];
  let expr = index.expr()?;

  let container_node = ProjectRedNode::new(project, file, expr.syntax().clone());
  let index_node = ProjectRedNode::new(project, file, index_expr_node.syntax().clone());

  let container = evaluate_node(db, container_node, runtime_scope)
    .get()
    .value(db)
    .value
    .clone()?;
  let index_obj = evaluate_node(db, index_node.clone(), runtime_scope)
    .get()
    .value(db)
    .value
    .clone()?;

  if let Some(number) = index_obj.as_td_number_obj()
    && let Some(length) = container.len(db)
  {
    let index = number.value(db).value as usize;
    if index >= length {
      let (trimmed_offset, trimmed_length) = index_node.node.trimmed_range();
      diagnostics.push(
        TdDiagnosticKind::IndexOutOfBounds { index, length }
          .into_error(trimmed_offset, trimmed_offset + trimmed_length),
      );
      return None;
    }
  }
  container.index(db, &index_obj)
}

fn construct_macro<'db>(
  db: &'db TypedownDatabase,
  kind: BuiltinMacroKind,
  args: Vec<ProjectRedNode>,
) -> Option<TdObjEnum<'db>> {
  match kind {
    BuiltinMacroKind::Fref => construct_fref(db, args),
  }
}

fn evaluate_interpolated<'db>(
  db: &'db TypedownDatabase,
  runtime_scope: RuntimeScope<'db>,
  string_lit: StringLit,
  project: Project,
  file: File,
) -> Option<TdObjEnum<'db>> {
  let mut value = String::new();
  for fragment in string_lit.fragments() {
    match fragment {
      Either::Left(text) => value.push_str(&text),
      Either::Right(interp) => {
        let inner_expr = interp.expr()?;
        let inner_node = ProjectRedNode::new(project, file, inner_expr.syntax().clone());
        let obj = evaluate_node(db, inner_node, runtime_scope)
          .get()
          .value(db)
          .value
          .clone()?;
        let to_string_func = obj.lookup_method(db, "to_string")?;
        let call_project = runtime_scope.value(db).scope.clone().project(db);
        let string_obj = to_string_func
          .call(db, call_project, Some(obj), vec![])
          .ok()?;
        let string_value = string_obj.as_td_string_obj()?;
        value.push_str(&string_value.value(db).value);
      }
    }
  }
  Some(TdStringObj::new(db, value).into())
}

// Walk an MdBody tree, collecting text and evaluating interpolations
fn evaluate_markdown_text<'db>(
  db: &'db TypedownDatabase,
  project_node: ProjectRedNode,
  runtime_scope: RuntimeScope<'db>,
) -> String {
  fn collect(
    db: &TypedownDatabase,
    project: Project,
    file: File,
    node: RedNode,
    runtime_scope: RuntimeScope<'_>,
    out: &mut String,
  ) {
    // Interp fragment: evaluate the inner expression and stringify
    if node.kind() == SyntaxKind::InterpFragment {
      if let Some(fragment) = InterpFragment::cast(node.clone())
        && let Some(expr) = fragment.expr()
      {
        let inner_node = ProjectRedNode::new(project, file, expr.syntax().clone());

        if let Some(obj) = evaluate_node(db, inner_node, runtime_scope)
          .get()
          .value(db)
          .value
          .clone()
          && let Some(to_string) = obj.lookup_method(db, "to_string")
        {
          let call_project = runtime_scope.value(db).scope.clone().project(db);
          if let Ok(string) = to_string.call(db, call_project, Some(obj), vec![])
            && let Some(string_value) = string.as_td_string_obj()
          {
            out.push_str(&string_value.value(db).value);
            return;
          }
        }
      }
      return;
    }
    // Math/code blocks/inlines: preserve as raw text
    if matches!(
      node.kind(),
      SyntaxKind::MathBlock
        | SyntaxKind::CodeBlock
        | SyntaxKind::InlineMath
        | SyntaxKind::InlineCode
    ) {
      out.push_str(&node.text());
      return;
    }
    // Leaf token: append text
    if node.is_token() {
      let text = node.text();
      if !text.is_empty() {
        out.push_str(&text);
      }
      return;
    }
    for child in node.children() {
      collect(db, project, file, child, runtime_scope, out);
    }
  }

  let mut result = String::new();
  collect(
    db,
    project_node.project,
    project_node.file,
    project_node.node.clone(),
    runtime_scope,
    &mut result,
  );
  result
}

fn mapping_entries_from_yaml_mapping(
  mapping: YamlMapping,
  project: Project,
  file: File,
) -> Vec<(String, ProjectRedNode)> {
  mapping
    .entries()
    .map(|(key, value)| {
      (
        key,
        ProjectRedNode::new(project, file, value.syntax().clone()),
      )
    })
    .collect()
}

fn mapping_entries_from_dict_lit(
  dict: DictLit,
  project: Project,
  file: File,
) -> Vec<(String, ProjectRedNode)> {
  dict
    .entries()
    .filter_map(|entry| {
      let key = entry.key()?;
      let value = entry.value()?;
      Some((
        key,
        ProjectRedNode::new(project, file, value.syntax().clone()),
      ))
    })
    .collect()
}

fn evaluate_mapping<'db>(
  db: &'db TypedownDatabase,
  typ: &TdTypEnum<'db>,
  entries: Vec<(String, ProjectRedNode)>,
) -> Option<TdObjEnum<'db>> {
  // Schema meta type: build schema type
  if typ.is_td_schema_meta_typ() {
    let prop_entries = entries
      .iter()
      .find(|(key, _)| key == "properties")
      .and_then(|(_, props_node)| {
        let mapping = YamlMapping::cast(props_node.node.clone()).or_else(|| {
          DictLit::cast(props_node.node.clone()).and_then(|_| {
            // DictLit can also act as a mapping
            None // handle below
          })
        })?;
        Some(mapping_entries_from_yaml_mapping(
          mapping,
          props_node.project,
          props_node.file,
        ))
      })
      .unwrap_or_default();
    let mut fields = BTreeMap::new();
    for (prop_name, prop_node) in prop_entries {
      if prop_name.starts_with('_') && TdSchemaTyp::builtin_field_typ(db, &prop_name).is_none() {
        fields.insert(
          prop_name,
          PropertyDescriptor {
            field_typ: LazyTyp::eager(get_never_typ(db).get().into()),
            default_value: None,
            computed_func: None,
          },
        );
        continue;
      }
      if let Some(descriptor) = resolve_property_descriptor(db, prop_node, &mut vec![]) {
        fields.insert(prop_name, descriptor);
      }
    }
    return Some(
      TdSchemaTyp::new(
        db,
        "anonymous".to_string(),
        BTreeMap::new(),
        fields,
        BTreeMap::new(),
        None,
        None,
      )
      .into(),
    );
  }

  // Schema type: build schema object
  if let TdTypEnum::TdSchemaTyp(schema_typ) = &typ {
    let mut builtins = BTreeMap::new();
    let mut fields = BTreeMap::new();
    for (key, value_node) in &entries {
      if key.starts_with('_') {
        builtins.insert(key.clone(), Either::Left(value_node.clone()));
      } else {
        fields.insert(key.clone(), Either::Left(value_node.clone()));
      }
    }
    let project = entries.first().map(|(_, node)| node.project)?;
    return Some(
      TdSchemaObj::new(db, (*schema_typ).into(), project, None, builtins, fields).into(),
    );
  }

  // Product type
  if let TdTypEnum::TdProductTyp(product_typ) = &typ {
    let mut builtins = BTreeMap::new();
    let mut fields = BTreeMap::new();
    for (key, value_node) in entries {
      if key.starts_with('_') {
        builtins.insert(key, Either::Left(value_node));
      } else {
        fields.insert(key, Either::Left(value_node));
      }
    }
    return Some(TdProductObj::new(db, (*product_typ).into(), None, builtins, fields).into());
  }

  let dict_entries: BTreeMap<_, _> = entries
    .into_iter()
    .map(|(key, value_node)| (key, Either::Left(value_node)))
    .collect();
  Some(TdDictObj::new(db, dict_entries).into())
}

fn construct_fref<'db>(
  db: &'db TypedownDatabase,
  args: Vec<ProjectRedNode>,
) -> Option<TdObjEnum<'db>> {
  let arg = args.first()?;
  let path_string = StringLit::cast(arg.node.clone()).and_then(|string| string.plain_value())?;

  let project = arg.project;
  let project_value = project.value(db);
  let files = &project_value.files;
  let root_dir = get_vault_config(db, project)
    .get()
    .value(db)
    .root_dir
    .clone();
  let file_dir = arg
    .file
    .value(db)
    .handle
    .path()
    .and_then(|path| path.parent().map(|path| path.to_path_buf()))
    .unwrap_or_else(|| root_dir.clone());
  let target_path = resolve_fref_path(&path_string, &file_dir, &root_dir)?;

  let target_file = *files.get(&target_path)?;
  let target_symbol = file_symbol(db, project, target_file)
    .get()
    .value(db)
    .value?;

  evaluate_resource(db, target_symbol)
    .get()
    .value(db)
    .value
    .clone()
}

#[cfg(test)]
mod tests;
