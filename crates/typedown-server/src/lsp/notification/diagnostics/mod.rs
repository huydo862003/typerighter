pub mod config;
pub mod typedown;
mod utils;

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;

use dashmap::DashMap;
use lsp_server::{Message, Notification};

use crate::core::analysis::Analysis;

#[derive(Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsOptions {
  pub include_lint: bool,
}

/* Public API */
pub fn publish_diagnostics(analysis: &Analysis) -> Vec<Notification> {
  let mut notifications = typedown::publish_diagnostics_for_project(analysis);
  notifications.extend(config::publish_diagnostics(analysis));
  notifications
}

pub fn publish_diagnostics_for_file(analysis: &Analysis, path: &Path) -> Vec<Notification> {
  typedown::publish_diagnostics_for_file(analysis, path)
}

/* Skip sending publishDiagnostics notifications whose diagnostics hash is unchanged */
pub fn send_changed_diagnostics(
  sender: &crossbeam_channel::Sender<Message>,
  last_hashes: &DashMap<String, u64>,
  notifications: Vec<Notification>,
) {
  for notification in notifications {
    if let (Some(uri), Some(diagnostics)) = (
      notification
        .params
        .get("uri")
        .and_then(|value| value.as_str()),
      notification.params.get("diagnostics"),
    ) {
      let hash = match diagnostics.as_array() {
        Some(items) if items.is_empty() => 0,
        _ => {
          let mut hasher = DefaultHasher::new();
          diagnostics.hash(&mut hasher);
          hasher.finish()
        }
      };
      if let Some(previous) = last_hashes.get(uri)
        && *previous == hash
      {
        continue;
      }
      last_hashes.insert(uri.to_owned(), hash);
    }
    if let Err(error) = sender.send(Message::Notification(notification)) {
      log::error!("Failed to send diagnostics: {error}");
      break;
    }
  }
}
