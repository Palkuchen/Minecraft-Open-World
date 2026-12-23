use std::sync::Arc;

use pumpkin_plugin_api::{
    Server,
    events::{EntityPickupItemEvent, EventHandler, EventRef},
};

use crate::Gate;

pub struct PickupGuard(pub Arc<Gate>);

impl EventHandler<EntityPickupItemEvent> for PickupGuard {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityPickupItemEvent>) {
        let Ok(mut pickup) = event.get() else { return };
        if self
            .0
            .figures
            .is_entity_in_transit(pickup.entity_id.cast_unsigned())
        {
            pickup.cancelled = true;
            let _ = event.set(pickup);
        }
    }
}
