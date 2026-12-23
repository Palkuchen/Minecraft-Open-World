use std::sync::Arc;

use pumpkin_plugin_api::{
    Server,
    events::{EventHandler, EventRef, PlayerMoveEvent},
};

use super::figure_id;
use crate::{Gate, transit::send_through_gate};

pub struct GateHandler(pub Arc<Gate>);

impl EventHandler<PlayerMoveEvent> for GateHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerMoveEvent>) {
        let Ok(movement) = event.get() else { return };
        if !self.0.level.is_in_gate(movement.to_position) {
            return;
        }
        let figure = figure_id(&movement.player);
        send_through_gate(Arc::clone(&self.0), movement.player, figure).await;
    }
}
