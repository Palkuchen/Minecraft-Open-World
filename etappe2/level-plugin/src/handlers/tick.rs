use std::sync::Arc;

use pumpkin_plugin_api::{
    Server,
    events::{EventHandler, EventRef, ServerTickEndEvent, ServerTickStartEvent},
};

use crate::{Hub, linger, saving::save_if_due, social::listen};

pub struct TickStart(pub Arc<Hub>);

/// The server waits for this handler, so the level stands still while it is saved.
pub struct TickEnd(pub Arc<Hub>);

impl EventHandler<ServerTickStartEvent> for TickStart {
    async fn handle(&self, _server: Server, _event: EventRef<'_, ServerTickStartEvent>) {
        self.0.clock.tick_started();
    }
}

impl EventHandler<ServerTickEndEvent> for TickEnd {
    async fn handle(&self, server: Server, _event: EventRef<'_, ServerTickEndEvent>) {
        let hub = &self.0;
        let _turn = hub.exclusive.lock().await;
        if let Ok(world) = hub.world(&server) {
            hub.ground.wake(&world).await;
            linger::watch(hub, &world);
        }
        save_if_due(hub, &server).await;
        listen(hub, &server);
    }
}
