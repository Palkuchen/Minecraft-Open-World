use std::sync::Arc;

use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{EventHandler, EventRef, PlayerLoginEvent},
};

use super::figure_id;
use crate::{Gate, figures::FigureState};

const REFUSED: &str =
    "Deine Figur ist noch auf einer anderen Ebene. Versuche es gleich noch einmal.";

pub struct LoginHandler(pub Arc<Gate>);

impl EventHandler<PlayerLoginEvent> for LoginHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerLoginEvent>) {
        let Ok(mut login) = event.get() else { return };
        let figure = figure_id(&login.player);
        match self.0.client.claim(&figure, &self.0.level.name) {
            Ok(snapshot) => {
                // Pumpkin tells the client its slot only while the figure spawns, right after this.
                if let Some(snapshot) = &snapshot {
                    login
                        .player
                        .get_inventory()
                        .set_selected_slot(snapshot.selected_slot);
                }
                self.0.figures.set(&figure, FigureState::Arriving(snapshot));
            }
            Err(error) => {
                tracing::warn!("figure {figure} refused: {error}");
                login.cancelled = true;
                login.kick_message = TextComponent::text(REFUSED);
                let _ = event.set(login);
            }
        }
    }
}
