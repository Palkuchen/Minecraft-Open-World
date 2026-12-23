use std::sync::Arc;

use pumpkin_plugin_api::{
    Server,
    events::{EventHandler, EventRef, PacketReceivedEvent},
};

use super::figure_id;
use crate::Gate;

/// Drops everything a released figure still tries to do on the old level.
pub struct PacketGuard(pub Arc<Gate>);

impl EventHandler<PacketReceivedEvent> for PacketGuard {
    async fn handle(&self, _server: Server, event: EventRef<'_, PacketReceivedEvent>) {
        if !self.0.figures.has_transit() {
            return;
        }
        let Ok(mut received) = event.get() else {
            return;
        };
        if self.0.figures.is_in_transit(&figure_id(&received.player)) {
            received.cancelled = true;
            let _ = event.set(received);
        }
    }
}
