//! Emit HTML directly from the typedown AST, with placeholders for shiki and KaTeX

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use typedown_types::istr::IStr;

use crate::db::derived::{get_vault_config, icon};
use crate::integrations::export::content::image;

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_node::evaluate_node;

use super::media::{MediaKind, ServiceEmbed, classify_media_url};
use crate::db::derived::get_component_contract::get_component_contract;
use crate::db::derived::name_resolver::referee::referee;
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::types::{
  File, Project, ProjectRedNode, ResourceFieldKind, SymbolKind, TdRuntimeObj,
};
use crate::integrations::export::utils::is_string_quoted;
use crate::syntax::ast::{
  AstNode, CodeBlock, InlineCode, InlineMath, InterpFragment, MathBlock, MdBlockId, MdBody, MdBold,
  MdBoldItalic, MdContainerBlock, MdFootnoteDefinition, MdFootnoteRef, MdHeading, MdHighlight,
  MdInlineElement, MdItalic, MdLink, MdLinkReferenceDefinition, MdMedia, MdStrikethrough, MdTable,
  MdTableCell, MdWikiLink, WikiLinkFragment,
};
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;

use crate::db::utils::{is_external_url, kebab_to_pascal, resolve_md_link_path};
use crate::integrations::bindings::file_ref::resolve_fref_target;
use crate::integrations::export::types::ExportedComponentResource;
use crate::integrations::export::utils::{
  extract_plain_text, html_escape, is_callout, resolve_vault_url, slugify, strip_quotes, unslugify,
};
use crate::syntax::ast::MdContainerShorthand;

/// Heading extracted during HTML emission
#[derive(Debug, Clone, serde::Serialize)]
pub struct ExportedHeading {
  pub level: u32,
  pub title: String,
  pub title_html: String,
  pub slug: String,
}

/// Result of HTML body emission
pub struct HtmlBodyResult {
  pub html: String,
  pub headings: Vec<ExportedHeading>,
  pub title: Option<String>,
  pub resources: Vec<ExportedComponentResource>,
}

pub fn export_html_body(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  body: &MdBody,
) -> HtmlBodyResult {
  let mut emitter = HtmlEmitter::new(db, project, file);
  emitter.emit_body(body);
  emitter.emit_footnotes();
  emitter.finish()
}

struct HtmlEmitter<'a> {
  db: &'a TypedownDatabase,
  project: Project,
  file: File,
  out: String,
  headings: Vec<ExportedHeading>,
  title: Option<String>,
  slug_counts: BTreeMap<String, usize>,
  seen_first_image: bool,
  resources: Vec<ExportedComponentResource>,
  footnote_order: Vec<IStr>,
  footnote_definitions: BTreeMap<IStr, RedNode>,
  footnote_ref_counts: BTreeMap<IStr, usize>,
}

impl<'a> HtmlEmitter<'a> {
  fn new(db: &'a TypedownDatabase, project: Project, file: File) -> Self {
    Self {
      db,
      project,
      file,
      out: String::new(),
      headings: Vec::new(),
      title: None,
      slug_counts: BTreeMap::new(),
      seen_first_image: false,
      resources: Vec::new(),
      footnote_order: Vec::new(),
      footnote_definitions: BTreeMap::new(),
      footnote_ref_counts: BTreeMap::new(),
    }
  }

  fn resolve_url(&self, url: &str) -> String {
    let config = crate::db::derived::get_vault_config::get_vault_config(self.db, self.project);
    let handle = self.file.value(self.db).handle.clone();
    let empty = PathBuf::new();
    let file_dir = handle
      .path()
      .unwrap_or(&empty)
      .parent()
      .and_then(|parent| {
        parent
          .strip_prefix(config.value(self.db).root_dir.clone())
          .ok()
      })
      .unwrap_or(Path::new(""));

    resolve_vault_url(url, &config.value(self.db).base_path, file_dir)
  }

  fn finish(self) -> HtmlBodyResult {
    HtmlBodyResult {
      html: self.out,
      headings: self.headings,
      title: self.title,
      resources: self.resources,
    }
  }

  fn write(&mut self, text: &str) {
    self.out.push_str(text);
  }

  fn write_escaped(&mut self, text: &str) {
    self.out.push_str(&html_escape(text));
  }

  // Block emission

  // Emit HTML for a reference-style link ([text][label] or [label][]), resolved via referee
  fn emit_reference_link(&mut self, node: &RedNode) {
    let mut link_text_nodes = vec![];
    let mut seen_rbracket = false;
    for child in node.children() {
      if child.kind() == SyntaxKind::RBracket && !seen_rbracket {
        seen_rbracket = true;
      } else if !seen_rbracket && child.kind() != SyntaxKind::LBracket {
        link_text_nodes.push(child);
      }
    }
    let project_node = ProjectRedNode::new(self.project, self.file, node.clone());
    let resolved_definition = referee(self.db, project_node)
      .value(self.db)
      .value
      .and_then(|symbol| match symbol.value(self.db).kind.clone() {
        SymbolKind::DocumentReferenceLink(_, _, definition_node, _) => {
          MdLinkReferenceDefinition::cast(definition_node.node)
            .and_then(|definition| definition.url_and_title())
        }
        _ => None,
      });
    if let Some((url, title)) = resolved_definition {
      let resolved = self.resolve_url(&url);
      let is_ext = is_external_url(&url);
      self.write("<a href=\"");
      self.write(&html_escape(&resolved));
      self.write("\"");
      if let Some(title) = title {
        self.write(" title=\"");
        self.write(&html_escape(&title));
        self.write("\"");
      }
      if is_ext {
        self.write(" target=\"_blank\" rel=\"noopener noreferrer\"");
      }
      self.write(">");
      for text_node in &link_text_nodes {
        self.emit_inline(text_node);
      }
      self.write("</a>");
    } else {
      self.write_escaped(node.text().as_str());
    }
  }

  fn emit_footnotes(&mut self) {
    if self.footnote_order.is_empty() {
      return;
    }

    self.write("<section class=\"td-footnotes\"><hr>\n<ol>\n");
    for index in 0..self.footnote_order.len() {
      let label = self.footnote_order[index].clone();
      let escaped_label = html_escape(label.as_str());
      self.write(&format!("<li id=\"fn-{escaped_label}\"><p>"));
      if let Some(definition_node) = self.footnote_definitions.get(&label).cloned()
        && let Some(definition) = MdFootnoteDefinition::cast(definition_node)
      {
        for inline in definition.inline_elements() {
          self.emit_inline(inline.syntax());
        }
      }
      self.write(&format!(
        " <a href=\"#fnref-{escaped_label}\" class=\"td-footnote-backref\">\u{21a9}\u{fe0e}</a></p></li>\n"
      ));
    }
    self.write("</ol>\n</section>\n");
  }

  fn emit_body(&mut self, body: &MdBody) {
    let mut children = body.syntax().children().filter(|child| {
      child.kind() != SyntaxKind::Whitespace && child.kind() != SyntaxKind::Newline
    });

    // strip first significant block if it is an H1 - the layout renders the title/label
    if let Some(first) = children.next()
      && !self.try_strip_leading_h1(&first)
    {
      self.emit_block(&first);
    }

    for child in children {
      self.emit_block(&child);
    }
  }

  // returns true if the node was a level-1 heading and was stripped
  fn try_strip_leading_h1(&mut self, node: &RedNode) -> bool {
    let Some(heading) = MdHeading::cast(node.clone()) else {
      return false;
    };
    if heading.level() != 1 {
      return false;
    }
    let plain_text: String = heading
      .inline_elements()
      .map(|element| extract_plain_text(element.syntax()))
      .collect();
    self.title = Some(plain_text.trim().to_string());
    true
  }

  fn emit_block(&mut self, node: &RedNode) {
    match node.kind() {
      SyntaxKind::MdHeading => self.emit_heading(node),
      SyntaxKind::MdHorizontalRule => self.write("<hr>\n"),
      SyntaxKind::MdParagraph => self.emit_paragraph(node),
      SyntaxKind::MdBlockquote => self.emit_blockquote(node),
      SyntaxKind::MdBulletList => self.emit_bullet_list(node),
      SyntaxKind::MdOrderedList => self.emit_ordered_list(node),
      SyntaxKind::MdTable => self.emit_table(node),
      SyntaxKind::MdContainerBlock => self.emit_container(node),
      SyntaxKind::MdContainerShorthand => self.emit_container_shorthand(node),
      SyntaxKind::CodeBlock => self.emit_code_block(node),
      SyntaxKind::MathBlock => self.emit_math_block(node),
      SyntaxKind::MdMedia => self.emit_media(node),
      SyntaxKind::MdLinkReferenceDefinition => {}
      SyntaxKind::MdFootnoteDefinition => {
        if let Some(def) = MdFootnoteDefinition::cast(node.clone()) {
          self.footnote_definitions.insert(def.label(), node.clone());
        }
      }
      _ => {}
    }
  }

  fn emit_heading(&mut self, node: &RedNode) {
    let Some(heading) = MdHeading::cast(node.clone()) else {
      return;
    };
    let level = heading.level();
    if level == 0 || level > 6 {
      return;
    }

    // Extract plain text for slug and title metadata
    let plain_text = {
      let mut text = String::new();
      for child in heading.inline_elements() {
        text.push_str(&extract_plain_text(child.syntax()));
      }
      text.trim().to_string()
    };
    let slug = self.make_unique_slug(&plain_text);

    if self.title.is_none() && level == 1 {
      self.title = Some(plain_text.clone());
    }

    let escaped_slug = html_escape(&slug);
    self.write(&format!("<h{level} id=\"{escaped_slug}\">"));
    let title_html_start = self.out.len();
    // Emit rich inline content (links, bold, etc) not just plain text
    for child in heading.inline_elements() {
      self.emit_inline(child.syntax());
    }
    let title_html = self.out[title_html_start..].to_string();

    self.headings.push(ExportedHeading {
      level: level as u32,
      title: plain_text.clone(),
      title_html,
      slug: slug.clone(),
    });
    self.write(&format!(
      "&nbsp;<a class=\"td-header-anchor\" href=\"#{escaped_slug}\" aria-label=\"Permalink to &quot;{}&quot;\">&#8203;</a>",
      html_escape(&plain_text)
    ));
    self.write(&format!("</h{level}>\n"));
  }

  fn emit_paragraph(&mut self, node: &RedNode) {
    // Wrap inline runs in <p>, break out block children directly
    let mut in_inline = false;

    for child in node.children() {
      if child.kind().is_md_block() {
        if in_inline {
          self.write("</p>\n");
          in_inline = false;
        }
        self.emit_block(&child);
      } else if matches!(child.kind(), SyntaxKind::Whitespace | SyntaxKind::Newline) {
        continue;
      } else {
        if !in_inline {
          self.write("<p>");
          in_inline = true;
        }
        self.emit_inline(&child);
      }
    }
    if in_inline {
      self.write("</p>\n");
    }
  }

  fn emit_blockquote(&mut self, node: &RedNode) {
    self.write("<blockquote>\n");
    for child in node.children() {
      let kind = child.kind();
      if kind == SyntaxKind::MdSymbol
        || kind == SyntaxKind::Whitespace
        || kind == SyntaxKind::Newline
      {
        continue;
      }
      self.emit_block(&child);
    }
    self.write("</blockquote>\n");
  }

  fn emit_callout_open(&mut self, name: &str, custom_title: Option<&str>) {
    let default_title = callout_default_title(name);
    let title_text = custom_title
      .map(html_escape)
      .unwrap_or_else(|| default_title.to_string());

    if name == "details" {
      self.write(&format!(
        r#"<div class="details td-callout td-details is-collapsed"><button class="td-details-summary" onclick="var p=this.parentElement;p.classList.toggle('is-collapsed');p.querySelector(':scope>.td-collapse').classList.toggle('is-collapsed')"><LucideIcon name="chevron-right" :size="14" class="td-details-chevron" />{title_text}</button><div class="td-collapse is-collapsed"><div>
"#
      ));
    } else {
      let title_class = if custom_title.is_some() {
        "td-callout-title"
      } else {
        "td-callout-title td-callout-title-default"
      };
      self.write(&format!(
        "<div class=\"{name} td-callout\"><p class=\"{title_class}\">{title_text}</p>\n"
      ));
    }
  }

  fn emit_callout_close(&mut self, name: &str) {
    if name == "details" {
      self.write("</div></div></div>\n");
    } else {
      self.write("</div>\n");
    }
  }

  fn emit_bullet_list(&mut self, node: &RedNode) {
    let has_task = node
      .children()
      .any(|child| child.kind() == SyntaxKind::MdTaskListItem);

    if has_task {
      self.write("<ul class=\"td-task-list\">\n");
    } else {
      self.write("<ul>\n");
    }

    for child in node.children() {
      match child.kind() {
        SyntaxKind::MdBulletListItem => self.emit_list_item(&child),
        SyntaxKind::MdTaskListItem => self.emit_task_list_item(&child),
        _ => {}
      }
    }
    self.write("</ul>\n");
  }

  fn emit_ordered_list(&mut self, node: &RedNode) {
    let start = extract_ordered_list_start_number(node);
    if start > 1 {
      self.write(&format!("<ol start=\"{start}\">\n"));
    } else {
      self.write("<ol>\n");
    }

    for child in node.children() {
      if child.kind() == SyntaxKind::MdOrderedListItem {
        self.emit_list_item(&child);
      }
    }
    self.write("</ol>\n");
  }

  fn emit_list_item(&mut self, node: &RedNode) {
    self.write("<li>");

    let has_block = node
      .green_children()
      .iter()
      .any(|child| child.kind().is_md_block());

    if has_block {
      self.write("\n");
      for child in node.children() {
        let kind = child.kind();
        if kind == SyntaxKind::MdSymbol
          || kind == SyntaxKind::MdNumber
          || kind == SyntaxKind::Whitespace
          || kind == SyntaxKind::Newline
        {
          continue;
        }
        if kind.is_md_block() {
          self.emit_block(&child);
        }
      }
    } else {
      self.emit_inline(node);
    }

    self.write("</li>\n");
  }

  fn emit_task_list_item(&mut self, node: &RedNode) {
    let checked = node
      .children()
      .any(|child| child.kind() == SyntaxKind::MdCheckbox && child.text().as_str().contains('x'));

    self.write("<li class=\"td-task-list-item\">");
    if checked {
      self.write("<input type=\"checkbox\" disabled checked> ");
    } else {
      self.write("<input type=\"checkbox\" disabled> ");
    }

    // Emit first paragraph in a <span> so it stays next to the checkbox
    // Block children (nested lists) go after the span
    self.write("<span>");
    let mut first_paragraph = true;
    let mut blocks: Vec<RedNode> = Vec::new();
    for child in node.children() {
      let kind = child.kind();
      if kind == SyntaxKind::MdSymbol
        || kind == SyntaxKind::Whitespace
        || kind == SyntaxKind::Newline
        || kind == SyntaxKind::MdCheckbox
      {
        continue;
      }
      if kind == SyntaxKind::MdParagraph && first_paragraph {
        first_paragraph = false;
        self.emit_inline(&child);
      } else if kind.is_md_block() {
        blocks.push(child);
      } else {
        self.emit_inline(&child);
      }
    }
    self.write("</span>");

    for block in blocks {
      self.write("\n");
      self.emit_block(&block);
    }

    self.write("</li>\n");
  }

  fn emit_table(&mut self, node: &RedNode) {
    let Some(table) = MdTable::cast(node.clone()) else {
      return;
    };

    let alignments = parse_separator_alignments(node);

    self.write("<table tabindex=\"0\">\n");

    if let Some(header) = table.header() {
      self.write("<thead><tr>\n");
      for (index, cell) in header.cells().enumerate() {
        self.emit_table_cell(&cell, "th", alignments.get(index).copied().flatten());
      }
      self.write("</tr></thead>\n");
    }

    self.write("<tbody>\n");
    for row in table.rows() {
      self.write("<tr>\n");
      for (index, cell) in row.cells().enumerate() {
        self.emit_table_cell(&cell, "td", alignments.get(index).copied().flatten());
      }
      self.write("</tr>\n");
    }
    self.write("</tbody>\n</table>\n");
  }

  fn emit_table_cell(&mut self, cell: &MdTableCell, tag: &str, align: Option<&str>) {
    if let Some(align) = align {
      self.write(&format!("<{tag} style=\"text-align:{align}\">"));
    } else {
      self.write(&format!("<{tag}>"));
    }
    self.emit_inline(cell.syntax());
    self.write(&format!("</{tag}>\n"));
  }

  fn emit_code_block(&mut self, node: &RedNode) {
    let Some(block) = CodeBlock::cast(node.clone()) else {
      return;
    };
    let lang = block.language().unwrap_or_default();
    let label = block.label().unwrap_or_default();
    let label = label.as_str();
    let value = block.value().unwrap_or_default();
    let value = value.as_str();

    // Extract title from props for diagram captions (strip quotes)
    let title_prop = block.title();

    // Mermaid blocks use a separate placeholder for client-side rendering
    if lang == "mermaid" {
      self.write("<pre class=\"td-mermaid-placeholder\"");
      if let Some(ref title) = title_prop {
        self.write(" data-title=\"");
        self.write_escaped(title);
        self.write("\"");
      }
      self.write("><code>");
      self.write_escaped(value);
      self.write("</code></pre>\n");
      return;
    }

    // D2 blocks use a separate placeholder for client-side rendering
    if lang == "d2" {
      self.write("<pre class=\"td-d2-placeholder\"");
      if let Some(ref title) = title_prop {
        self.write(" data-title=\"");
        self.write_escaped(title);
        self.write("\"");
      }
      self.write("><code>");
      self.write_escaped(value);
      self.write("</code></pre>\n");
      return;
    }

    self.write("<pre class=\"td-code-placeholder\"");
    if !lang.is_empty() {
      self.write(" data-lang=\"");
      self.write_escaped(&lang);
      self.write("\"");
    }
    if !label.is_empty() {
      self.write(" data-meta=\"");
      self.write_escaped(label);
      self.write("\"");
    }
    for (key, value) in block.props() {
      self.write(" data-");
      self.write_escaped(&key);
      self.write("=\"");
      self.write_escaped(&value.unwrap_or_default());
      self.write("\"");
    }
    self.write("><code>");
    self.write_escaped(value);
    self.write("</code></pre>\n");
  }

  fn emit_math_block(&mut self, node: &RedNode) {
    let Some(block) = MathBlock::cast(node.clone()) else {
      return;
    };
    let value = block.value().unwrap_or_default();
    self.write("<div class=\"td-math-block\">");
    self.write_escaped(value.as_str());
    self.write("</div>\n");
  }

  fn emit_container(&mut self, node: &RedNode) {
    let (label, title) = extract_container_label_and_title(node);

    if label.is_empty() {
      return;
    }

    let contract = self
      .project
      .value(self.db)
      .custom_component_contract
      .map(|file| get_component_contract(self.db, file));

    if is_callout(&label)
      && !contract.is_some_and(|result| {
        result
          .value(self.db)
          .entries
          .iter()
          .find(|entry| entry.name == label)
          .is_some()
      })
    {
      self.emit_callout_container(node, &label, title.as_deref());
    } else {
      self.emit_component_container(node, &label);
    }
  }

  fn emit_callout_container(&mut self, node: &RedNode, name: &str, custom_title: Option<&str>) {
    self.emit_callout_open(name, custom_title);
    for child in node.children() {
      if child.kind() == SyntaxKind::MdContainerSlot {
        self.emit_slot_blocks(&child);
      }
    }
    self.emit_callout_close(name);
  }

  fn emit_component_container(&mut self, node: &RedNode, label: &str) {
    // Skip containers with empty or invalid labels to avoid broken HTML
    if label.is_empty()
      || !label
        .chars()
        .all(|char| char.is_alphanumeric() || char == '-')
    {
      return;
    }

    let props = extract_container_props(node);
    let prop_string = if props.is_empty() {
      String::new()
    } else {
      format!(" {props}")
    };

    self.write(&format!("<{label}{prop_string}>\n"));

    let mut saw_separator = false;
    let mut current_slot_name: Option<String> = None;

    for child in node.children() {
      match child.kind() {
        SyntaxKind::MdContainerSlot => {
          if !saw_separator {
            self.emit_slot_blocks(&child);
          } else if current_slot_name.is_some() {
            self.emit_slot_blocks(&child);
            self.write("</template>\n");
            current_slot_name = None;
          }
        }
        SyntaxKind::MdContainerSlotSeparator => {
          saw_separator = true;
          let name = extract_slot_name(&child);
          if let Some(ref n) = name {
            self.write(&format!("<template #{n}>\n"));
            current_slot_name = name;
          }
        }
        _ => {}
      }
    }

    // Close any trailing open slot template (empty named slot)
    if current_slot_name.is_some() {
      self.write("</template>\n");
    }

    self.write(&format!("</{label}>\n"));

    // Extract component resources if the contract declares them
    let block = MdContainerBlock::cast(node.clone());
    if let Some(block) = &block {
      self.extract_component_resources(node, label, &block.prop_values());
    }
  }

  // Collect slot text and prop values from a container for components that declare a resource
  fn extract_component_resources(
    &mut self,
    container: &RedNode,
    label: &str,
    prop_values: &BTreeMap<String, String>,
  ) {
    // Look up the component contract (components.json)
    let contract_file = match self.project.value(self.db).custom_component_contract {
      Some(file) => file,
      None => return,
    };

    // Find the component entry by kebab or PascalCase name
    let contract = get_component_contract(self.db, contract_file);
    let pascal_label = kebab_to_pascal(label);
    let component_entries = contract.value(self.db).entries.clone();
    let Some(component) = component_entries
      .iter()
      .find(|entry| entry.name == label || entry.name == pascal_label)
    else {
      return;
    };

    // Check if the component declares a resource with extractable fields
    let Some(declared_fields) = &component.resource else {
      return;
    };

    // Extract each declared field from the container's slots or props
    let mut extracted = BTreeMap::new();
    for (field_name, source) in declared_fields {
      match source.kind {
        ResourceFieldKind::Slot => {
          if let Some(html) = self.extract_slot_html(container, &source.name) {
            extracted.insert(field_name.clone(), serde_json::Value::String(html));
          }
        }
        ResourceFieldKind::Prop => {
          if let Some(value) = prop_values.get(&source.name) {
            let typed = serde_json::from_str::<serde_json::Value>(value)
              .unwrap_or_else(|_| serde_json::Value::String(value.clone()));
            extracted.insert(field_name.clone(), typed);
          }
        }
      }
    }

    // Emit the resource if any fields were extracted
    if !extracted.is_empty() {
      self.resources.push(ExportedComponentResource {
        component_type: component.name.clone(),
        fields: extracted,
      });
    }
  }

  // Render a slot's content as HTML using a fresh emitter
  fn extract_slot_html(&self, container: &RedNode, target_slot: &str) -> Option<String> {
    let slot_node = find_target_slot(container, target_slot)?;
    let mut sub = HtmlEmitter {
      db: self.db,
      project: self.project,
      file: self.file,
      out: String::new(),
      headings: Vec::new(),
      slug_counts: BTreeMap::new(),
      title: None,
      seen_first_image: true,
      resources: Vec::new(),
      footnote_order: Vec::new(),
      footnote_definitions: BTreeMap::new(),
      footnote_ref_counts: BTreeMap::new(),
    };

    for child in slot_node.children() {
      let kind = child.kind();

      if kind == SyntaxKind::Whitespace || kind == SyntaxKind::Newline {
        continue;
      }
      if kind.is_md_block() {
        sub.emit_block(&child);
      } else if kind != SyntaxKind::MdSymbol {
        sub.emit_inline(&child);
      }
    }

    let html = sub.out.trim().to_string();

    if html.is_empty() { None } else { Some(html) }
  }

  fn emit_container_shorthand(&mut self, node: &RedNode) {
    let Some(shorthand) = MdContainerShorthand::cast(node.clone()) else {
      return;
    };
    let Some(label) = shorthand.label() else {
      return;
    };
    let props = extract_container_props(node);

    if props.is_empty() {
      self.write(&format!("<{label} />\n"));
    } else {
      self.write(&format!("<{label} {props} />\n"));
    }

    self.extract_component_resources(node, label.as_str(), &shorthand.prop_values());
  }

  fn emit_slot_blocks(&mut self, node: &RedNode) {
    for child in node.children() {
      let kind = child.kind();
      if kind == SyntaxKind::Whitespace || kind == SyntaxKind::Newline {
        continue;
      }
      self.emit_block(&child);
    }
  }

  // Inline emission

  fn emit_inline(&mut self, node: &RedNode) {
    match node.kind() {
      SyntaxKind::MdBold => self.emit_wrapped(
        "strong",
        MdBold::cast(node.clone())
          .unwrap()
          .inline_elements()
          .map(|element| element.syntax().clone()),
      ),
      SyntaxKind::MdItalic => self.emit_wrapped(
        "em",
        MdItalic::cast(node.clone())
          .unwrap()
          .inline_elements()
          .map(|element| element.syntax().clone()),
      ),
      SyntaxKind::MdBoldItalic => {
        self.write("<strong><em>");
        MdBoldItalic::cast(node.clone())
          .unwrap()
          .inline_elements()
          .for_each(|element| self.emit_inline(element.syntax()));
        self.write("</em></strong>");
      }
      SyntaxKind::MdStrikethrough => self.emit_wrapped(
        "s",
        MdStrikethrough::cast(node.clone())
          .unwrap()
          .inline_elements()
          .map(|element| element.syntax().clone()),
      ),
      SyntaxKind::MdHighlight => self.emit_wrapped(
        "mark",
        MdHighlight::cast(node.clone())
          .unwrap()
          .inline_elements()
          .map(|element| element.syntax().clone()),
      ),
      SyntaxKind::MdComment => {}
      SyntaxKind::MdLink => self.emit_link(node),
      SyntaxKind::MdReferenceLink => self.emit_reference_link(node),
      SyntaxKind::MdMedia => self.emit_media(node),
      SyntaxKind::MdWikiLink => self.emit_wiki_link(node),
      SyntaxKind::MdBlockId => self.emit_block_id(node),
      SyntaxKind::MdLinkReferenceDefinition => {}
      SyntaxKind::MdFootnoteDefinition => {}
      SyntaxKind::MdFootnoteRef => {
        if let Some(footnote_ref) = MdFootnoteRef::cast(node.clone()) {
          let label = footnote_ref.label();
          let escaped_label = html_escape(label.as_str());
          let display_index = match self
            .footnote_order
            .iter()
            .position(|existing| existing == &label)
          {
            Some(position) => position + 1,
            None => {
              self.footnote_order.push(label.clone());
              self.footnote_order.len()
            }
          };
          let count = self.footnote_ref_counts.entry(label).or_insert(0);
          *count += 1;
          // First ref gets bare id, subsequent refs get a numeric suffix to avoid duplicate IDs
          let id_suffix = if *count == 1 {
            String::new()
          } else {
            format!("-{count}")
          };
          self.write(&format!(
            "<sup class=\"td-footnote-ref\"><a href=\"#fn-{escaped_label}\" id=\"fnref-{escaped_label}{id_suffix}\">[{display_index}]</a></sup>"
          ));
        }
      }
      SyntaxKind::MdText => self.write_escaped(node.text().as_str()),
      SyntaxKind::MdHtmlEntity => self.write(node.text().as_str()),
      SyntaxKind::MdEmoji => self.emit_emoji(node),
      SyntaxKind::InlineCode => self.emit_inline_code(node),
      SyntaxKind::InlineMath => self.emit_inline_math(node),
      SyntaxKind::InterpFragment => self.emit_interp(node),
      SyntaxKind::CodeLit => self.emit_code_lit(node),
      SyntaxKind::MathLit => self.emit_math_lit(node),
      _ => {
        if node.as_token().is_some() {
          let text = node.text();
          self.write_escaped(text.as_str());
        } else {
          for child in node.children() {
            self.emit_inline(&child);
          }
        }
      }
    }
  }

  fn emit_wrapped(&mut self, tag: &str, children: impl Iterator<Item = RedNode>) {
    self.write(&format!("<{tag}>"));
    children.for_each(|child| self.emit_inline(&child));
    self.write(&format!("</{tag}>"));
  }

  fn emit_link(&mut self, node: &RedNode) {
    let Some(link) = MdLink::cast(node.clone()) else {
      return;
    };
    let raw_url = link
      .url()
      .map(|text| text.value().to_string())
      .unwrap_or_default();
    let url = self.resolve_url(&raw_url);
    let title = link.title().map(|text| text.value().to_string());
    let title_attribute = title
      .as_ref()
      .map(|title| format!(" title=\"{}\"", html_escape(title)))
      .unwrap_or_default();

    // Check for an embedded image (linked image / badge syntax)
    let has_media = node
      .children()
      .any(|child| child.kind() == SyntaxKind::MdMedia);

    if is_external_url(&url) && !url.starts_with("mailto:") && !has_media {
      self.write("<LucideIcon name=\"arrow-up-right\" class=\"td-external-link-icon\" />");
      self.write(&format!(
        "<a href=\"{}\" class=\"td-external-link\" target=\"_blank\" rel=\"noopener noreferrer\"{}>",
        html_escape(&url),
        title_attribute
      ));
    } else if is_external_url(&url) {
      self.write(&format!(
        "<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\"{}>",
        html_escape(&url),
        title_attribute
      ));
    } else {
      self.write(&format!(
        "<a href=\"{}\"{}>",
        html_escape(&url),
        title_attribute
      ));
    }

    if has_media {
      for child in node.children() {
        if child.kind() == SyntaxKind::MdMedia {
          self.emit_media(&child);
        }
      }
    } else {
      // Emit inline children between [ and ] (link text, not URL)
      let mut in_text = false;
      for child in node.children() {
        if child.kind() == SyntaxKind::LBracket {
          in_text = true;
          continue;
        }
        if child.kind() == SyntaxKind::RBracket {
          break;
        }
        if in_text && MdInlineElement::cast(child.clone()).is_some() {
          self.emit_inline(&child);
        }
      }
    }
    self.write("</a>");
  }

  fn emit_wiki_link(&mut self, node: &RedNode) {
    let Some(wiki_link) = MdWikiLink::cast(node.clone()) else {
      return;
    };
    let resource_name = wiki_link.resource_name();
    let fragment = wiki_link.parsed_fragment();

    let display = html_escape(
      &wiki_link.display_text().unwrap_or_else(|| match &fragment {
        Some(WikiLinkFragment::Heading(heading)) => heading.clone(),
        _ => unslugify(resource_name.as_str()),
      }),
    );

    let project_node = ProjectRedNode::new(self.project, self.file, node.clone());
    let target_file = referee(self.db, project_node)
      .value(self.db)
      .value
      .and_then(|symbol| match symbol.value(self.db).kind.clone() {
        SymbolKind::UserDefinedResource(_, file)
        | SymbolKind::UserDefinedSchema(_, file)
        | SymbolKind::Asset(_, _, file)
        | SymbolKind::DocumentHeading(_, file, ..)
        | SymbolKind::DocumentBlockId(_, file, ..) => Some(file),
        _ => None,
      });

    let fragment_part = match &fragment {
      Some(WikiLinkFragment::BlockId(block_id)) => format!("#{}", html_escape(block_id)),
      Some(WikiLinkFragment::Heading(heading)) => format!("#{}", html_escape(&slugify(heading))),
      None => String::new(),
    };

    let target_file_url = target_file.and_then(|f| self.resolve_file_url(f));

    match target_file_url {
      Some(url) => {
        self.write(&format!(
          "<a href=\"{}{}\" class=\"td-wiki-link\">{display}</a>",
          html_escape(&url),
          fragment_part
        ));
      }
      None if resource_name.is_empty() => {
        // Same-file fragment link: [[#Heading]] or [[#^blockid]]
        self.write(&format!(
          "<a href=\"{}\" class=\"td-wiki-link\">{display}</a>",
          fragment_part
        ));
      }
      None => {
        // Unresolved wiki link
        self.write(&format!(
          "<a class=\"td-wiki-link td-wiki-link-broken\" data-target=\"{}\">{display}</a>",
          html_escape(resource_name.as_str())
        ));
      }
    }
  }

  fn emit_block_id(&mut self, node: &RedNode) {
    let Some(block_id) = MdBlockId::cast(node.clone()) else {
      return;
    };
    let id = block_id.id();
    self.write(&format!(
      "<span id=\"{}\" class=\"td-block-id\"></span>",
      html_escape(id.as_str())
    ));
  }

  fn resolve_file_url(&self, target_file: File) -> Option<String> {
    let config = get_vault_config::get_vault_config(self.db, self.project);
    let root_dir = config.value(self.db).root_dir.clone();
    let target_handle = target_file.value(self.db).handle.clone();
    let path = target_handle.path()?;
    let relative = path.strip_prefix(&*root_dir).ok()?;
    let url_path = relative
      .with_extension("")
      .to_string_lossy()
      .replace('\\', "/");
    let current_handle = self.file.value(self.db).handle.clone();
    let file_dir = current_handle
      .path()
      .and_then(|path| path.parent())
      .and_then(|parent| parent.strip_prefix(&*root_dir).ok())
      .unwrap_or(std::path::Path::new(""));
    Some(resolve_vault_url(
      &url_path,
      &config.value(self.db).base_path,
      file_dir,
    ))
  }

  fn emit_media(&mut self, node: &RedNode) {
    let Some(media) = MdMedia::cast(node.clone()) else {
      return;
    };
    let alt = media
      .alt()
      .map(|text| text.value().to_string())
      .unwrap_or_default();
    let raw_url = media
      .url()
      .map(|text| text.value().to_string())
      .unwrap_or_default();
    let url = self.resolve_url(&raw_url);
    let title = media.title().map(|text| text.value().to_string());

    match classify_media_url(&url) {
      MediaKind::Image => self.emit_media_image(&raw_url, &url, &alt, title.as_deref()),
      MediaKind::Pdf => self.emit_media_pdf(&url, &alt, title.as_deref()),
      MediaKind::GithubCode => self.emit_media_github(&url, &alt, title.as_deref()),
      MediaKind::ServiceEmbed(embed) => {
        self.emit_media_iframe(&alt, title.as_deref(), &embed);
      }
      MediaKind::GenericIframe => {
        self.emit_media_iframe(&alt, title.as_deref(), &ServiceEmbed::generic_iframe(&url));
      }
    }
  }

  fn emit_media_image(
    &mut self,
    raw_url: &str,
    resolved_url: &str,
    alt: &str,
    title: Option<&str>,
  ) {
    let dimensions = self.resolve_image_dimensions(raw_url);
    let dimension_attributes = dimensions
      .map(|(width, height)| format!(" width=\"{width}\" height=\"{height}\""))
      .unwrap_or_default();

    let loading = if self.seen_first_image {
      " loading=\"lazy\" decoding=\"async\""
    } else {
      self.seen_first_image = true;
      " fetchpriority=\"high\" decoding=\"async\""
    };

    if let Some(caption) = title {
      self.write("<figure>");
      self.write(&format!(
        "<img src=\"{}\" alt=\"{}\" title=\"{}\"{loading}{dimension_attributes}>",
        html_escape(resolved_url),
        html_escape(alt),
        html_escape(caption)
      ));
      self.write("<figcaption>");
      self.write_escaped(caption);
      self.write("</figcaption>");
      self.write("</figure>\n");
    } else {
      self.write(&format!(
        "<img src=\"{}\" alt=\"{}\"{loading}{dimension_attributes}>",
        html_escape(resolved_url),
        html_escape(alt)
      ));
    }
  }

  fn emit_media_pdf(&mut self, url: &str, _alt: &str, _title: Option<&str>) {
    let escaped_url = html_escape(url);
    let filename = url
      .split(['?', '#'])
      .next()
      .unwrap_or(url)
      .rsplit('/')
      .next()
      .unwrap_or(url);
    let escaped_label = html_escape(filename);

    self.write(&format!(
      "<PdfCard src=\"{escaped_url}\" label=\"{escaped_label}\" />\n"
    ));
  }

  fn resolve_image_dimensions(&self, raw_url: &str) -> Option<(u32, u32)> {
    let url = raw_url.trim();
    if is_external_url(url) {
      return None;
    }
    let config = get_vault_config::get_vault_config(self.db, self.project);
    let root_dir = config.value(self.db).root_dir.clone();
    let file_path = self
      .file
      .value(self.db)
      .handle
      .path()
      .cloned()
      .unwrap_or_default();
    let file_dir = file_path.parent().unwrap_or(Path::new(""));
    let path = resolve_md_link_path(url, file_dir, &root_dir, "/");
    let mut file = std::fs::File::open(&path).ok()?;
    let dim = image::get_image_dimensions(&mut file)?;
    Some((dim.width, dim.height))
  }

  fn emit_media_github(&mut self, url: &str, alt: &str, title: Option<&str>) {
    self.write("<div class=\"td-github-placeholder\"");
    self.write(&format!(" data-url=\"{}\"", html_escape(url.trim())));
    if !alt.is_empty() {
      self.write(&format!(" data-label=\"{}\"", html_escape(alt)));
    }
    if let Some(caption) = title {
      self.write(&format!(" data-title=\"{}\"", html_escape(caption)));
    }
    self.write("></div>\n");
  }

  fn emit_media_iframe(&mut self, alt: &str, title: Option<&str>, embed: &ServiceEmbed) {
    let has_caption = title.is_some();
    if has_caption {
      self.write("<figure class=\"td-embed\">");
    }

    // Wrapper reserves space (via style) and shows loading state
    self.write("<div class=\"td-embed-wrapper\"");
    if !embed.style.is_empty() {
      self.write(&format!(" style=\"{}\"", html_escape(embed.style)));
    }
    self.write(">");

    self.write("<iframe");
    self.write(&format!(" src=\"{}\"", html_escape(&embed.embed_url)));
    if !alt.is_empty() {
      self.write(&format!(" title=\"{}\"", html_escape(alt)));
    }
    if !embed.allow.is_empty() {
      self.write(&format!(" allow=\"{}\"", html_escape(embed.allow)));
    }
    if !embed.sandbox.is_empty() {
      self.write(&format!(" sandbox=\"{}\"", html_escape(embed.sandbox)));
    }
    self.write(" loading=\"lazy\" frameborder=\"0\" allowfullscreen");
    self.write("></iframe>");
    self.write("</div>\n");

    if let Some(caption) = title {
      self.write("<figcaption>");
      self.write_escaped(caption);
      self.write("</figcaption>");
      self.write("</figure>\n");
    }
  }

  fn emit_emoji(&mut self, node: &RedNode) {
    let text = node.text();
    let text = text.as_str();
    // Strip the surrounding colons: :name: -> name
    let name = &text[1..text.len() - 1];
    match icon::lookup_emoji(name) {
      Some(emoji) => self.write(emoji),
      // Unknown shortcode - emit as plain text
      None => self.write_escaped(text),
    }
  }

  fn emit_inline_code(&mut self, node: &RedNode) {
    let Some(code) = InlineCode::cast(node.clone()) else {
      return;
    };
    let value = code.value().unwrap_or_default();
    self.write("<code>");
    self.write_escaped(value.as_str());
    self.write("</code>");
  }

  fn emit_inline_math(&mut self, node: &RedNode) {
    let Some(math) = InlineMath::cast(node.clone()) else {
      return;
    };
    let value = math.value().unwrap_or_default();
    self.write("<span class=\"td-math-inline\">");
    self.write_escaped(value.as_str());
    self.write("</span>");
  }

  fn emit_code_lit(&mut self, node: &RedNode) {
    for child in node.children() {
      match child.kind() {
        SyntaxKind::InlineCode => return self.emit_inline_code(&child),
        SyntaxKind::CodeBlock => return self.emit_code_block(&child),
        _ => {}
      }
    }
  }

  fn emit_math_lit(&mut self, node: &RedNode) {
    for child in node.children() {
      match child.kind() {
        SyntaxKind::InlineMath => return self.emit_inline_math(&child),
        SyntaxKind::MathBlock => return self.emit_math_block(&child),
        _ => {}
      }
    }
  }

  fn emit_interp(&mut self, node: &RedNode) {
    let Some(fragment) = InterpFragment::cast(node.clone()) else {
      return;
    };
    let Some(expr) = fragment.expr() else {
      return;
    };
    let expr_node = expr.syntax().clone();

    // Try fref resolution first
    if let Some(html) = self.try_resolve_fref_html(&expr_node) {
      self.write(&html);
      return;
    }

    // Fall back to expression evaluation
    let project_node = ProjectRedNode::new(self.project, self.file, expr_node);
    let scope = get_file_runtime_scope(self.db, self.project, self.file);
    let evaluated_result = evaluate_node(self.db, project_node, scope);
    if let Some(obj) = evaluated_result.value(self.db).value.clone() {
      self.write_escaped(&obj.to_display_string(self.db));
    }
  }

  fn try_resolve_fref_html(&mut self, node: &RedNode) -> Option<String> {
    let target = resolve_fref_target(self.db, self.project, self.file, node)?;

    if target.is_image {
      let loading = if self.seen_first_image {
        "loading=\"lazy\" decoding=\"async\""
      } else {
        self.seen_first_image = true;
        "fetchpriority=\"high\" decoding=\"async\""
      };
      return Some(format!(
        "<img src=\"{}\" alt=\"{}\" {loading}>",
        html_escape(&target.url),
        html_escape(&target.name)
      ));
    }

    let icon_html = target
      .icon
      .map(|name| format!("<LucideIcon name=\"{name}\" class=\"td-inline-icon\" />"))
      .unwrap_or_default();

    Some(format!(
      "<a href=\"{}\" class=\"td-fref-link\">{icon_html}{}</a>",
      html_escape(&target.url),
      html_escape(&target.name)
    ))
  }

  // Utilities

  fn make_unique_slug(&mut self, text: &str) -> String {
    let base = slugify(text);
    let count = self.slug_counts.entry(base.clone()).or_insert(0);
    let slug = if *count == 0 {
      base.clone()
    } else {
      format!("{base}-{count}")
    };
    *count += 1;
    slug
  }
}

// HTML-specific helpers

fn callout_default_title(name: &str) -> &'static str {
  match name {
    "tip" => "TIP",
    "info" => "INFO",
    "warning" => "WARNING",
    "danger" => "DANGER",
    "details" => "Details",
    "note" => "NOTE",
    "important" => "IMPORTANT",
    "caution" => "CAUTION",
    _ => "",
  }
}

fn parse_separator_alignments(table_node: &RedNode) -> Vec<Option<&'static str>> {
  for child in table_node.children() {
    if child.kind() == SyntaxKind::MdTableSeparatorRow {
      let text = child.text();
      return text
        .as_str()
        .split('|')
        .filter(|string| !string.trim().is_empty())
        .map(|cell| {
          let cell = cell.trim();
          let starts = cell.starts_with(':');
          let ends = cell.ends_with(':');
          match (starts, ends) {
            (true, true) => Some("center"),
            (true, false) => Some("left"),
            (false, true) => Some("right"),
            (false, false) => None,
          }
        })
        .collect();
    }
  }
  Vec::new()
}

// Extract the container label (possibly kebab like `td-alert`) and optional title text
// (for callouts, e.g. `:::warning My title`) in a single pass
fn extract_container_label_and_title(node: &RedNode) -> (String, Option<String>) {
  // Detect whether this is a ::: container or a > [!type] Obsidian callout
  let first_symbol = node
    .children()
    .find(|child| child.kind() == SyntaxKind::MdSymbol)
    .map(|child| child.text());

  if first_symbol.as_ref().map(|symbol| symbol.as_str()) == Some(">") {
    return extract_obsidian_callout_label_and_title(node);
  }

  let mut label = String::new();
  let mut title_raw = String::new();
  let mut seen_opening = false;
  let mut label_done = false;

  for child in node.children() {
    if child.kind() == SyntaxKind::MdSymbol && child.text() == ":::" && !seen_opening {
      seen_opening = true;
      continue;
    }
    if !seen_opening {
      continue;
    }
    match child.kind() {
      SyntaxKind::Newline => break,
      SyntaxKind::MdContainerPropBlock => break,
      SyntaxKind::Whitespace => {
        // Whitespace before the label: skip; after: label is done, append to title
        if !label.is_empty() {
          label_done = true;
          title_raw.push_str(child.text().as_str());
        }
      }
      SyntaxKind::Ident if !label_done => {
        label.push_str(child.text().as_str());
      }
      SyntaxKind::MdSymbol if !label_done && child.text() == "-" && !label.is_empty() => {
        label.push('-');
      }
      _ => {
        if !label.is_empty() {
          label_done = true;
          title_raw.push_str(child.text().as_str());
        }
      }
    }
  }

  if label.is_empty() {
    return (String::new(), None);
  }

  let title = {
    let trimmed = title_raw.trim();
    if trimmed.is_empty() {
      None
    } else {
      Some(trimmed.to_string())
    }
  };

  (label, title)
}

// Extract label and title from > [!type] optional title structure
// Node children: > (space) [ ! type ] (space) title... (newline) (MdContainerSlot)
fn extract_obsidian_callout_label_and_title(node: &RedNode) -> (String, Option<String>) {
  let mut label = String::new();
  let mut title_raw = String::new();
  let mut past_closing_bracket = false;

  for child in node.children() {
    if child.kind() == SyntaxKind::MdContainerSlot || child.kind() == SyntaxKind::Newline {
      break;
    }
    if child.kind() == SyntaxKind::RBracket {
      past_closing_bracket = true;
      continue;
    }
    if past_closing_bracket {
      if child.kind() != SyntaxKind::Whitespace || !title_raw.is_empty() {
        title_raw.push_str(child.text().as_str());
      }
      continue;
    }
    if child.kind() == SyntaxKind::Ident {
      label.push_str(child.text().as_str());
    }
    if child.kind() == SyntaxKind::MdSymbol && child.text() == "-" && !label.is_empty() {
      label.push('-');
    }
  }

  let title = {
    let trimmed = title_raw.trim();
    if trimmed.is_empty() {
      None
    } else {
      Some(trimmed.to_string())
    }
  };

  (label, title)
}

fn extract_container_props(node: &RedNode) -> String {
  for child in node.children() {
    if child.kind() == SyntaxKind::MdContainerPropBlock {
      let mut props = Vec::new();
      for item in child.children() {
        if item.kind() != SyntaxKind::MdContainerPropItem {
          continue;
        }
        let text = item.text().as_str().trim().to_string();
        if text.is_empty() {
          continue;
        }
        let Some(eq) = text.find('=') else {
          props.push(text);
          continue;
        };
        let key = &text[..eq];

        let raw_value = &text[eq + 1..];
        let value = strip_quotes(raw_value);

        if is_string_quoted(raw_value) {
          // Quoted: pass as string attribute
          props.push(format!("{key}=\"{}\"", html_escape(value)));
        } else {
          // Unquoted: use v-bind so Vue preserves the JS type
          props.push(format!(":{key}=\"{}\"", html_escape(value)));
        }
      }
      return props.join(" ");
    }
  }
  String::new()
}

fn extract_slot_name(node: &RedNode) -> Option<String> {
  let text = node.text();
  let rest = text.as_str().trim().strip_prefix("===")?;
  let name = rest.trim();
  if name.is_empty() {
    None
  } else {
    Some(name.to_string())
  }
}

// Extract plain text from a named slot inside a container
// "default" matches the first slot (before any === separator)
fn find_target_slot(container: &RedNode, target_slot: &str) -> Option<RedNode> {
  let mut is_target = target_slot == "default";

  for child in container.children() {
    match child.kind() {
      SyntaxKind::MdContainerSlot if is_target => return Some(child),
      SyntaxKind::MdContainerSlotSeparator => {
        is_target = extract_slot_name(&child).is_some_and(|name| name == target_slot);
      }
      _ => {}
    }
  }

  None
}

fn extract_ordered_list_start_number(node: &RedNode) -> usize {
  for child in node.children() {
    if child.kind() == SyntaxKind::MdOrderedListItem {
      for child in child.children() {
        if child.kind() == SyntaxKind::MdNumber {
          return child.text().as_str().parse().unwrap_or(1);
        }
      }
    }
  }
  1
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::syntax::green::cache::Cache;
  use crate::syntax::parse::ctx::{ParseCtx, ParseResult};
  use std::cell::RefCell;
  use std::rc::Rc;
  use typedown_types::string_stream::StringStream;

  fn parse_body(input: &str) -> RedNode {
    let full = format!("---\n---\n{}", input);
    let stream = StringStream::new(&full);
    let cache = Rc::new(RefCell::new(Cache::new()));
    let ctx = ParseCtx::new(stream, cache);
    let ParseResult { ast, .. } = ctx.parse();
    RedNode::from_green(0, ast)
  }

  fn find_first(node: &RedNode, kind: SyntaxKind) -> Option<RedNode> {
    if node.kind() == kind {
      return Some(node.clone());
    }
    for child in node.children() {
      if let Some(found) = find_first(&child, kind) {
        return Some(found);
      }
    }
    None
  }

  fn export_props(input: &str) -> String {
    let root = parse_body(input);
    let block = find_first(&root, SyntaxKind::MdContainerBlock).unwrap();
    extract_container_props(&block)
  }

  /* table alignment parsing */

  // Colon position in separator cells determines alignment
  #[test]
  fn export_table_alignment_parsing_should_map_colon_positions() {
    let text = "| :--- | :---: | ---: | --- |";
    let aligns: Vec<Option<&str>> = text
      .split('|')
      .filter(|string| !string.trim().is_empty())
      .map(|cell| {
        let cell = cell.trim();
        let starts = cell.starts_with(':');
        let ends = cell.ends_with(':');
        match (starts, ends) {
          (true, true) => Some("center"),
          (true, false) => Some("left"),
          (false, true) => Some("right"),
          (false, false) => None,
        }
      })
      .collect();
    assert_eq!(
      aligns,
      vec![Some("left"), Some("center"), Some("right"), None]
    );
  }

  /* heading slug deduplication */

  // Identical headings get -1, -2 suffixes
  #[test]
  fn export_slug_dedup_should_append_numeric_suffix() {
    let mut counts = BTreeMap::new();
    let make = |counts: &mut BTreeMap<String, usize>, text: &str| -> String {
      let base = slugify(text);
      let count = counts.entry(base.clone()).or_insert(0);
      let slug = if *count == 0 {
        base.clone()
      } else {
        format!("{base}-{count}")
      };
      *count += 1;
      slug
    };

    assert_eq!(make(&mut counts, "Foo"), "foo");
    assert_eq!(make(&mut counts, "Foo"), "foo-1");
    assert_eq!(make(&mut counts, "Foo"), "foo-2");
    assert_eq!(make(&mut counts, "Bar"), "bar");
  }

  /* container prop serialization */

  // Unquoted value becomes v-bind
  #[test]
  fn export_bare_ident_as_vbind_should_use_colon_prefix() {
    assert_eq!(
      export_props(
        r#"
:::flashcard{revealed=true}
:::
"#
      ),
      r#":revealed="true""#
    );
  }

  // Numeric value becomes v-bind
  #[test]
  fn export_number_as_vbind_should_use_colon_prefix() {
    assert_eq!(
      export_props(
        r#"
:::chart{count=42}
:::
"#
      ),
      r#":count="42""#
    );
  }

  // Quoted string becomes plain attribute
  #[test]
  fn export_quoted_string_as_attribute_should_omit_colon_prefix() {
    assert_eq!(
      export_props(
        r#"
:::card{title="hello"}
:::
"#
      ),
      r#"title="hello""#
    );
  }

  // Array literal becomes v-bind
  #[test]
  fn export_array_as_vbind_should_use_colon_prefix() {
    assert_eq!(
      export_props(
        r#"
:::chart{data=[1, 2, 3]}
:::
"#
      ),
      r#":data="[1, 2, 3]""#
    );
  }

  // Nested array literal becomes v-bind
  #[test]
  fn export_nested_array_as_vbind_should_use_colon_prefix() {
    assert_eq!(
      export_props(
        r#"
:::chart{matrix=[[1, 2], [3, 4]]}
:::
"#
      ),
      r#":matrix="[[1, 2], [3, 4]]""#
    );
  }

  // Negative number becomes v-bind
  #[test]
  fn export_negative_number_as_vbind_should_use_colon_prefix() {
    assert_eq!(
      export_props(
        r#"
:::widget{offset=-1}
:::
"#
      ),
      r#":offset="-1""#
    );
  }

  // Object literal becomes v-bind with HTML-escaped inner quotes
  #[test]
  fn export_dict_as_vbind_should_escape_inner_quotes() {
    // Inner quotes become &quot; via HTML attribute escaping
    // Vue decodes them back to " before evaluating the v-bind expression
    assert_eq!(
      export_props(
        r#"
:::chart{config={color: "red", size: 10}}
:::
"#,
      ),
      r#":config="{color: &quot;red&quot;, size: 10}""#
    );
  }

  // Mixed prop types serialize correctly in one pass
  #[test]
  fn export_mixed_props_should_serialize_each_type_correctly() {
    assert_eq!(
      export_props(
        r#"
:::comp{a=true b="hello" c=[1, 2] d=42}
:::
"#
      ),
      r#":a="true" b="hello" :c="[1, 2]" :d="42""#
    );
  }

  // Boolean flag without value passes through as bare attribute
  #[test]
  fn export_flag_prop_should_emit_bare_attribute() {
    assert_eq!(
      export_props(
        r#"
:::flashcard{disabled}
:::
"#
      ),
      "disabled"
    );
  }

  /* paragraph vs list disambiguation */

  // Bold followed by dash-space parses as paragraph, not bullet list
  #[test]
  fn export_bold_then_dash_should_be_paragraph_not_list() {
    let root = parse_body(
      r#"
**title** - content
"#,
    );
    let paragraph = find_first(&root, SyntaxKind::MdParagraph);
    let list = find_first(&root, SyntaxKind::MdBulletList);

    assert!(
      paragraph.is_some(),
      "**title** - content should be parsed as a paragraph"
    );
    assert!(
      list.is_none(),
      "**title** - content should not contain a bullet list"
    );
  }

  /* media inside list items */

  // Standalone media inside a list item is a block child
  #[test]
  fn export_media_in_list_item_should_be_detected_as_block() {
    let root = parse_body(
      r#"
- ![](report.pdf)
"#,
    );
    let list_item = find_first(&root, SyntaxKind::MdBulletListItem);

    assert!(list_item.is_some());
    let list_item = list_item.unwrap();
    let has_block = list_item
      .green_children()
      .iter()
      .any(|child| child.kind().is_md_block());

    assert!(has_block, "list item with media should have block children");
  }

  // Text then media in a list item produces at least two block children
  #[test]
  fn export_text_then_media_in_list_item_should_have_multiple_block_children() {
    let root = parse_body(
      r#"
- Download here
  ![](report.pdf)
"#,
    );
    let list_item = find_first(&root, SyntaxKind::MdBulletListItem);

    assert!(list_item.is_some());
    let list_item = list_item.unwrap();
    let block_count = list_item
      .children()
      .filter(|child| child.kind().is_md_block())
      .count();

    assert!(
      block_count >= 2,
      "list item with text paragraph + media should have at least 2 block children, got {block_count}"
    );
  }
}
