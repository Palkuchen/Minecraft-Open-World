//! Tells the level plugin about fights. Without that plugin the messages simply get lost.

use plugin_messages::{LEVEL_PLUGIN, ToLevel, encode};
use pumpkin_plugin_api::ipc::send_ipc_message;

/// Returns whether it was there and listened.
pub async fn tell(message: ToLevel) -> bool {
    let answer = send_ipc_message(LEVEL_PLUGIN.to_owned(), encode(&message)).await;
    if let Ok(Err(refusal)) = &answer {
        tracing::warn!("the level plugin refused {message:?}: {refusal}");
    }
    matches!(answer, Ok(Ok(_)))
}
