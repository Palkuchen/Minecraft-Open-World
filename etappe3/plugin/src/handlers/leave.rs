use pumpkin_plugin_api::{
    Server,
    events::{EventHandler, EventRef, PlayerLeaveEvent},
};

use super::Handler;

impl EventHandler<PlayerLeaveEvent> for Handler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerLeaveEvent>) {
        if let Ok(leave) = event.get() {
            self.0.fighters.forget(&leave.player);
        }
    }
}
