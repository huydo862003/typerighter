// Tracked query: validate custom component usage in a file against the component contract

use typedown_incremental::query_derived;

use crate::db::TypedownDatabase;
use crate::db::derived::get_component_contract::get_component_contract;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::{CustomComponentCheckResult, CustomComponentTyp, File, Project};
use crate::db::utils::{is_callout, kebab_to_camel, kebab_to_pascal};
use crate::syntax::ast::{AstNode, MdContainerBlock, MdContainerShorthand};
use crate::syntax::diagnostic::*;
use crate::syntax::red::RedNode;
use typedown_incremental::QueryDatabase;

#[query_derived]
pub fn check_custom_components<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  file: File,
) -> CustomComponentCheckResult<'db> {
  let Some(contract_file) = project.custom_component_contract(db) else {
    // No .typedown/components.json: skip component validation
    return CustomComponentCheckResult::new(db, vec![]);
  };

  let contract = get_component_contract(db, contract_file)
    .entries(db)
    .clone();
  let root = parse_file(db, project, file).ast(db).node.clone();
  let mut diagnostics = Vec::new();
  collect(&root, &contract, &mut diagnostics);
  CustomComponentCheckResult::new(db, diagnostics)
}

fn collect(node: &RedNode, contract: &[CustomComponentTyp], diagnostics: &mut Vec<TdDiagnostic>) {
  if let Some(block) = MdContainerBlock::cast(node.clone()) {
    if let Some(name) = block.label() {
      validate(node, &name, contract, diagnostics);
    }
  } else if let Some(shorthand) = MdContainerShorthand::cast(node.clone())
    && let Some(name) = shorthand.label()
  {
    validate(node, &name, contract, diagnostics);
  }

  for child in node.children() {
    collect(&child, contract, diagnostics);
  }
}

pub(crate) fn validate(
  node: &RedNode,
  name: &str,
  contract: &[CustomComponentTyp],
  diagnostics: &mut Vec<TdDiagnostic>,
) {
  let (start_offset, len) = node.trimmed_range();
  let end_offset = start_offset + len;

  let pascal_name = kebab_to_pascal(name);
  let Some(entry) = contract
    .iter()
    .find(|component_entry| component_entry.name == name || component_entry.name == pascal_name)
  else {
    // Callouts (e.g. "note", "warning") are valid without a contract entry
    // If a callout name is registered in the contract, it falls through and is validated normally
    if is_callout(name) {
      return;
    }
    diagnostics.push(
      TdDiagnosticKind::UnknownComponent {
        name: name.to_string(),
      }
      .into_warning(start_offset, end_offset),
    );
    return;
  };

  let Some(props) = &entry.props else {
    // No props declared in contract: skip prop validation
    return;
  };

  let provided_props = MdContainerBlock::cast(node.clone())
    .map(|block| block.prop_names())
    .or_else(|| MdContainerShorthand::cast(node.clone()).map(|container| container.prop_names()))
    .unwrap_or_default();

  for prop in props {
    if prop.required
      && !provided_props
        .iter()
        .any(|provided_prop| provided_prop == &prop.name)
    {
      diagnostics.push(
        TdDiagnosticKind::MissingRequiredProp {
          prop: prop.name.clone(),
          component: name.to_string(),
        }
        .into_warning(start_offset, end_offset),
      );
    }
  }

  for prop_name in &provided_props {
    // Match both exact name and kebab-to-camel conversion (col-span -> colSpan)
    if !props
      .iter()
      .any(|prop| prop.name == *prop_name || prop.name == kebab_to_camel(prop_name))
    {
      diagnostics.push(
        TdDiagnosticKind::UnknownProp {
          prop: prop_name.clone(),
          component: name.to_string(),
        }
        .into_warning(start_offset, end_offset),
      );
    }
  }

  // Deprecation warning
  if let Some(message) = &entry.deprecated {
    diagnostics.push(
      TdDiagnosticKind::DeprecatedComponent {
        component: name.to_string(),
        message: message.clone(),
      }
      .into_warning(start_offset, end_offset),
    );
  }

  // Slot validation (only container blocks have slots, not shorthands)
  if !entry.slots.is_empty() {
    let used_slots = MdContainerBlock::cast(node.clone())
      .map(|block| block.slot_names())
      .unwrap_or_default();
    for used_slot in &used_slots {
      if !entry.slots.iter().any(|slot| slot == used_slot) {
        diagnostics.push(
          TdDiagnosticKind::UnknownSlot {
            slot: used_slot.clone(),
            component: name.to_string(),
          }
          .into_warning(start_offset, end_offset),
        );
      }
    }
  }
}

#[cfg(test)]
mod tests;
