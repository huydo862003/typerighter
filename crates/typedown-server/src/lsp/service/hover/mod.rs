use lsp_types::{Hover, HoverContents, HoverParams, MarkupContent, MarkupKind};

use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::evaluate::evaluate_typ::evaluate_typ;
use typedown_lang::db::derived::get_component_contract::get_component_contract;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::members::members;
use typedown_lang::db::derived::name_resolver::referee::referee;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::db::derived::typechecker::actual_node_typ::actual_node_typ;
use typedown_lang::db::derived::typechecker::expected_node_typ::expected_node_typ;
use typedown_lang::db::derived::typechecker::get_symbol_typ::get_symbol_typ;
use typedown_lang::db::types::derived::obj_system::TdStaticTyp;
use typedown_lang::db::types::{
  File, Project, ProjectRedNode, Scope, ScopeKind, Symbol, SymbolKind, TdTypEnum,
};
use typedown_lang::db::utils::{is_external_url, kebab_to_pascal};
use typedown_lang::syntax::ast::StringLit;
use typedown_lang::syntax::ast::{
  AstNode, Expr, MdContainerBlock, MdContainerShorthand, MdFootnoteDefinition, MdLink, MdMedia,
};
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;

use crate::core::analysis::Analysis;
use crate::core::utils::ast::{
  containing_fref_expr, find_ancestor, get_nearest_expr_ancestor, is_in_mapping_value_position,
  node_at_offset,
};
use crate::core::utils::position::lsp_position_to_byte_offset;
use crate::core::utils::uri::uri_to_path;
use crate::lsp::service::utils::symbol::get_resource_label;

pub fn resolve_hover(analysis: &Analysis, params: HoverParams) -> Option<Hover> {
  let db = analysis.db.as_ref();

  // Get the current file that requests hover information
  let project = analysis.project;
  let uri = &params.text_document_position_params.text_document.uri;
  let path = uri_to_path(uri)?;

  // Parse the current file
  let file = *project.value(db).files.clone().get(&path)?;
  let root_node = parse_file(db, project, file).value(db).ast.node.clone();
  let rope = analysis.file_rope(&path)?;

  // Get the hovered node
  let hovered_offset =
    lsp_position_to_byte_offset(&rope, params.text_document_position_params.position)?
      .saturating_sub(1);
  let hovered_node = node_at_offset(root_node, hovered_offset)?;

  // fref hover: show target label and schema
  if let Some(text) = build_fref_hover(db, project, &hovered_node) {
    return Some(create_hover(text));
  }

  // Markdown link/image hover: show target info
  if let Some(text) = build_link_hover(db, project, file, &hovered_node) {
    return Some(create_hover(text));
  }

  // Container component name hover: show props and slots
  if let Some(text) = build_component_hover(db, project, &hovered_node) {
    return Some(create_hover(text));
  }

  // Footnote ref hover: show the definition text
  if let Some(text) = build_footnote_hover(db, project, file, &hovered_node) {
    return Some(create_hover(text));
  }

  // _type/_extends value: show schema fields
  if let Some(text) = resolve_schema_hover(db, project, &hovered_node) {
    return Some(create_hover(text));
  }

  let text = if is_in_mapping_value_position(&hovered_node) {
    // Value position: show declared type if available, otherwise inferred type
    let expr = get_nearest_expr_ancestor(&hovered_node)?;
    let project_node = ProjectRedNode::new(project, file, expr.syntax().clone());
    let expected_typ = &expected_node_typ(db, project_node.clone()).value(db).typ;
    let actual_typ = actual_node_typ(db, project_node).value(db).typ.as_ref()?;

    match expected_typ {
      Some(expected_typ) => format_typ_label(db, expected_typ),
      None => actual_typ.display_name(db),
    }
  } else if find_ancestor(&hovered_node, SyntaxKind::YamlMappingEntryKey).is_some() {
    // Key position: show the field name with its declared type
    let entry_key = find_ancestor(&hovered_node, SyntaxKind::YamlMappingEntryKey)?;
    let entry = entry_key.parent()?;
    let entry_value = entry
      .children()
      .find(|child| child.kind() == SyntaxKind::YamlMappingEntryValue)?;
    let value_expr = entry_value.children().find_map(Expr::cast)?;
    let project_node = ProjectRedNode::new(project, file, value_expr.syntax().clone());
    let typ = expected_node_typ(db, project_node).value(db).typ.as_ref()?;
    let key_text = entry_key
      .green_children()
      .iter()
      .find_map(|child| {
        let token = child.as_token()?;
        (token.kind() == SyntaxKind::Ident)
          .then(|| token.text())
          .flatten()
      })?
      .as_str()
      .to_string();

    format!("{key_text}: {}", format_typ_label(db, typ))
  } else {
    return None;
  };

  Some(Hover {
    contents: HoverContents::Markup(MarkupContent {
      kind: MarkupKind::Markdown,
      value: format!("```\n{text}\n```"),
    }),
    range: None,
  })
}

// Resolve hover text for a fref() argument: show target label and schema
fn build_fref_hover(db: &TypedownDatabase, project: Project, node: &RedNode) -> Option<String> {
  let call = containing_fref_expr(node)?;
  let path_string = call.args().into_iter().next().and_then(|arg| {
    StringLit::cast(arg.syntax().clone()).and_then(|string| string.plain_value())
  })?;

  let config = get_vault_config(db, project);
  let root_dir = &config.value(db).root_dir;
  let target_path = root_dir.join(path_string.as_str());
  let target_file = *project.value(db).files.get(&target_path)?;
  let symbol = file_symbol(db, project, target_file).value(db).value?;

  Some(format_resource_hover(db, symbol, path_string.as_str()))
}

// Format hover text for a resolved resource file
fn format_resource_hover(db: &TypedownDatabase, symbol: Symbol, path: &str) -> String {
  let schema_name = get_symbol_typ(db, symbol)
    .value(db)
    .typ
    .as_ref()
    .map(|typ| typ.display_name(db));
  let label = get_resource_label(db, symbol);

  let mut parts = vec![];
  if let Some(label) = label {
    parts.push(format!("**{label}**"));
  }
  if let Some(schema) = schema_name {
    parts.push(schema);
  }
  parts.push(format!("`{path}`"));

  parts.join("\n\n")
}

fn format_typ_label(db: &TypedownDatabase, typ: &TdTypEnum) -> String {
  if let Some(sum) = typ.as_td_sum_typ() {
    let members = &sum.value(db).members;
    let has_null = members.iter().any(|member| {
      member
        .resolve(db)
        .is_some_and(|typ| typ.as_td_null_typ().is_some())
    });
    if has_null {
      // Display non-null members joined by " | " with "?" suffix
      let non_null: Vec<String> = members
        .iter()
        .filter(|member| {
          member
            .resolve(db)
            .is_none_or(|typ| typ.as_td_null_typ().is_none())
        })
        .filter_map(|member| member.resolve(db).map(|typ| typ.display_name(db)))
        .collect();
      return format!("{}?", non_null.join(" | "));
    }
  }
  typ.display_name(db)
}

fn create_hover(text: String) -> Hover {
  Hover {
    contents: HoverContents::Markup(MarkupContent {
      kind: MarkupKind::Markdown,
      value: text,
    }),
    range: None,
  }
}

// Resolve a _type/_extends value to its schema definition
fn resolve_schema_hover(db: &TypedownDatabase, project: Project, node: &RedNode) -> Option<String> {
  let entry = find_ancestor(node, SyntaxKind::YamlMappingEntry)?;

  let key = entry
    .children()
    .find(|child| child.kind() == SyntaxKind::YamlMappingEntryKey)?;
  let key_text = key.text();
  let key_text = key_text.as_str().trim();
  if key_text != "_type" && key_text != "_extends" {
    return None;
  }

  let value = entry
    .children()
    .find(|child| child.kind() == SyntaxKind::YamlMappingEntryValue)?;
  let schema_name = value.text();
  let schema_name = schema_name.as_str().trim();

  let scope = Scope::new(db, ScopeKind::Project(project));
  let project_members = members(db, scope);
  let member_map = &project_members.value(db).members;
  let symbol = member_map.get(&typedown_types::istr::IStr::new(schema_name))?;
  let typ = evaluate_typ(db, *symbol).value(db).typ.as_ref()?;
  typ.as_td_schema_typ()?;

  Some(build_schema_hover_text(db, typ))
}

// Show schema name and its fields
fn build_schema_hover_text(db: &TypedownDatabase, typ: &TdTypEnum) -> String {
  let name = typ.display_name(db);
  let fields = typ.get_fields(db);
  if fields.is_empty() {
    return name;
  }

  let mut field_lines: Vec<String> = fields
    .iter()
    .map(|(field_name, lazy)| {
      let typ_name = lazy
        .resolve(db)
        .map(|typ| format_typ_label(db, &typ))
        .unwrap_or_else(|| "unknown".to_string());
      format!("  {field_name}: {typ_name}")
    })
    .collect();
  field_lines.sort();

  format!(
    "**{name}**
```yaml
{}
```",
    field_lines.join("\n")
  )
}

// Show hover info for markdown link or image targets
fn build_link_hover(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
) -> Option<String> {
  let url = if let Some(link_node) = find_ancestor(node, SyntaxKind::MdLink) {
    MdLink::cast(link_node)?
      .url()
      .map(|text| text.value().to_string())?
  } else {
    let media_node = find_ancestor(node, SyntaxKind::MdMedia)?;
    MdMedia::cast(media_node)?
      .url()
      .map(|text| text.value().to_string())?
  };

  if is_external_url(&url) || url.starts_with('#') {
    return None;
  }

  let config = get_vault_config(db, project);
  let root_dir = &config.value(db).root_dir;
  let target_path = if url.starts_with('/') {
    root_dir.join(url.trim_start_matches('/'))
  } else {
    let handle = file.value(db).handle.clone();
    let file_dir = handle.path()?.parent()?;
    file_dir.join(&url)
  };

  let target_file = *project.value(db).files.get(&target_path)?;
  let symbol = file_symbol(db, project, target_file).value(db).value?;

  Some(format_resource_hover(
    db,
    symbol,
    &target_path.display().to_string(),
  ))
}

// Hover over a container component name: show props, slots, and deprecation info
fn build_component_hover(
  db: &TypedownDatabase,
  project: Project,
  node: &RedNode,
) -> Option<String> {
  // Only trigger on the opening line: the node must be an Ident (component name token) or MdSymbol (the ::: marker) that is a direct child of the container block
  if !matches!(node.kind(), SyntaxKind::Ident | SyntaxKind::MdSymbol) {
    return None;
  }
  let container = node.parent()?;
  if container.kind() != SyntaxKind::MdContainerBlock
    && container.kind() != SyntaxKind::MdContainerShorthand
  {
    return None;
  }

  let component_name = MdContainerBlock::cast(container.clone())
    .and_then(|block| block.label())
    .or_else(|| MdContainerShorthand::cast(container).and_then(|container| container.label()))?;
  let component_name_str = component_name.to_string();
  let pascal = kebab_to_pascal(&component_name_str);

  let contract_file = project.value(db).custom_component_contract?;
  let contract = get_component_contract(db, contract_file);
  let entries = &contract.value(db).entries;
  let entry = entries
    .iter()
    .find(|entry| entry.name == component_name_str || entry.name == pascal)?;

  let mut lines = vec![format!("**{}**", component_name)];

  if let Some(message) = &entry.deprecated {
    lines.push(format!(
      "
**Deprecated:** {}",
      message
    ));
  }

  lines.push(format!(
    "
Source: `{}`",
    entry.source
  ));

  if let Some(properties) = &entry.props
    && !properties.is_empty()
  {
    lines.push(
      "
**Props:**"
        .to_string(),
    );
    for property in properties {
      let suffix = if property.required { "" } else { "?" };
      let description = property
        .description
        .as_ref()
        .map(|description| format!(" - {description}"))
        .unwrap_or_default();
      lines.push(format!(
        "- `{}`: `{}{}`{}",
        property.name, property.typ_name, suffix, description
      ));
    }
  }

  if !entry.slots.is_empty() {
    lines.push(
      "
**Slots:**"
        .to_string(),
    );
    for slot in &entry.slots {
      lines.push(format!("- `{}`", slot));
    }
  }

  Some(lines.join("\n"))
}

fn build_footnote_hover(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
) -> Option<String> {
  let ref_node = find_ancestor(node, SyntaxKind::MdFootnoteRef)?;
  let symbol = referee(db, ProjectRedNode::new(project, file, ref_node))
    .value(db)
    .value?;

  if let SymbolKind::DocumentFootnoteDefinition(_, _, ref definition_node, ref label) =
    symbol.value(db).kind
  {
    let definition_text = MdFootnoteDefinition::cast(definition_node.node.clone())
      .map(|definition| {
        definition
          .inline_elements()
          .map(|inline| inline.syntax().text().as_str().to_string())
          .collect::<String>()
          .trim()
          .to_string()
      })
      .unwrap_or_default();

    Some(format!("[^{label}]: {definition_text}"))
  } else {
    None
  }
}

#[cfg(test)]
mod tests;
