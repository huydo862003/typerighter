use crossbeam_channel::Sender;
use lsp_server::{Message, Notification};

use crate::rpc::contract::RpcError;

pub fn parse_params<T: serde::de::DeserializeOwned>(
  params: serde_json::Value,
) -> Result<T, RpcError> {
  serde_json::from_value(params).map_err(|error| RpcError::invalid_params(error.to_string()))
}

pub fn send_notification<T: serde::Serialize>(sender: &Sender<Message>, method: &str, params: &T) {
  let notification = Notification::new(method.to_string(), serde_json::to_value(params).unwrap());
  let _ = sender.send(Message::Notification(notification));
}
