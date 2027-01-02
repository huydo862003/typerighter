//! One provider per `CursorPosition`; `complete` is the dispatch

mod code_block;
mod container;
mod emoji;
mod field_key;
mod follow_back;
mod footnote;
mod fref;
mod imports;
mod interpolation;
mod member_access;
mod type_name;
mod value;
mod wiki_link;

use lsp_types::{CompletionItem, CompletionItemKind};
use typedown_lang::db::derived::name_resolver::members::members;
use typedown_lang::db::derived::name_resolver::scope::scope;
use typedown_lang::db::types::{ProjectRedNode, SymbolKind};
use typedown_lang::syntax::ast::{AstNode, MdLinkReferenceDefinition};

use super::position::CursorPosition;
use crate::lsp::service::utils::cursor::CursorContext;

/// `None` means there is nothing to offer at this position
pub(super) fn complete(
  ctx: &CursorContext,
  position: CursorPosition,
) -> Option<Vec<CompletionItem>> {
  match position {
    CursorPosition::CodeBlockFence => code_block::complete(ctx),
    CursorPosition::ContainerLabel { builtin_callouts } => {
      container::complete_label(ctx, builtin_callouts)
    }
    CursorPosition::ContainerProps { container } => container::complete_props(ctx, &container),
    CursorPosition::ContainerSlot { separator } => container::complete_slots(ctx, &separator),
    CursorPosition::TypeName => Some(type_name::complete(ctx)),
    CursorPosition::MemberAccess { binary } => member_access::complete(ctx, &binary),
    CursorPosition::FrefArg => Some(fref::complete_arg(ctx)),
    CursorPosition::FollowBackFieldArg { call } => {
      Some(follow_back::complete_field_arg(ctx, &call))
    }
    CursorPosition::FollowFieldArg { call } => {
      Some(follow_back::complete_follow_field_arg(ctx, &call))
    }
    CursorPosition::ImportsValue => Some(imports::complete(ctx)),
    CursorPosition::Interpolation => Some(interpolation::complete(ctx)),
    CursorPosition::Value => Some(value::complete(ctx)),
    CursorPosition::FieldKey => field_key::complete(ctx),
    CursorPosition::ReferenceLinkLabel => complete_reference_link_label(ctx),
    CursorPosition::ReferenceLinkDefinitionUrl => Some(imports::complete(ctx)),
    CursorPosition::FootnoteLabel => footnote::complete_label(ctx),
    CursorPosition::WikiLinkTarget => wiki_link::complete_target(ctx),
    CursorPosition::Emoji => Some(emoji::complete(ctx)),
  }
}

fn complete_reference_link_label(ctx: &CursorContext) -> Option<Vec<CompletionItem>> {
  let project_node = ProjectRedNode::new(ctx.project, ctx.file, ctx.node.clone());
  let file_scope = scope(ctx.db, project_node);
  let scope_members = members(ctx.db, file_scope);
  let items: Vec<CompletionItem> = scope_members
    .value(ctx.db)
    .members
    .clone()
    .values()
    .filter_map(|symbol| match symbol.value(ctx.db).kind.clone() {
      SymbolKind::DocumentReferenceLink(_, _, definition_node, label) => {
        let detail = MdLinkReferenceDefinition::cast(definition_node.node)
          .and_then(|definition| definition.url_and_title())
          .map(|(url, _)| url);
        Some(CompletionItem {
          label: label.to_string(),
          detail,
          kind: Some(CompletionItemKind::REFERENCE),
          ..Default::default()
        })
      }
      _ => None,
    })
    .collect();
  (!items.is_empty()).then_some(items)
}
