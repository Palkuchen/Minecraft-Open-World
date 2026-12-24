mod death;
mod input;
mod leave;
mod melee;
mod surge;

use std::sync::Arc;

use pumpkin_plugin_api::{
    Context, EventPriority,
    events::{
        EntityDamageByEntityEvent, EntityKnockbackByEntityEvent, EntityKnockbackEvent,
        PlayerAnimationEvent, PlayerDeathEvent, PlayerInputEvent, PlayerInteractEntityEvent,
        PlayerInteractEvent, PlayerLeaveEvent, PlayerSwapHandsEvent,
    },
};

use crate::Combat;

const CAN_EDIT: bool = true;

pub struct Handler(Arc<Combat>);

pub fn register(context: &Context, combat: &Arc<Combat>) {
    macro_rules! listen {
        ($($event:ty),+ $(,)?) => {$(
            context.register_event_handler::<$event, _>(
                Handler(Arc::clone(combat)),
                EventPriority::Normal,
                CAN_EDIT,
            );
        )+};
    }
    listen!(
        PlayerInteractEntityEvent,
        EntityDamageByEntityEvent,
        EntityKnockbackByEntityEvent,
        EntityKnockbackEvent,
        PlayerSwapHandsEvent,
        PlayerInputEvent,
        PlayerAnimationEvent,
        PlayerLeaveEvent,
        PlayerDeathEvent,
        PlayerInteractEvent,
    );
}
