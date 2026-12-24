use std::sync::Arc;

use figures::{protocol::Action, social::Channel};
use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{EventHandler, EventRef, PlayerChatEvent},
};

use super::account_of;
use crate::Hub;

const NOT_SENT: &str = "Deine Nachricht konnte nicht gesendet werden.";

/// Chat goes through the keeper, so that every level shows it.
pub struct Chat(pub Arc<Hub>);

impl EventHandler<PlayerChatEvent> for Chat {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        let Ok(mut chat) = event.get() else { return };
        let say = Action::Say {
            account: account_of(&chat.player),
            channel: Channel::Everyone,
            text: chat.message.clone(),
        };
        if let Err(error) = self.0.keeper.expect_done(say) {
            tracing::warn!("chat message lost: {error}");
            let notice = TextComponent::text(NOT_SENT);
            chat.player.send_system_message(notice, false);
        }
        chat.cancelled = true;
        let _ = event.set(chat);
    }
}
