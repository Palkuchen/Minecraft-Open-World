//! Nobody builds, breaks or changes anything in a locked world. Registered only if it is locked.

use pumpkin_plugin_api::{
    Server,
    events::{
        BlockBreakEvent, BlockPlaceEvent, EventHandler, EventRef, PlayerBucketEmptyEvent,
        PlayerBucketFillEvent, PlayerInteractEvent,
    },
    events_wit::InteractAction,
};

/// Blocks that may be used, because using them changes nothing that lasts.
const USABLE_BLOCKS: [&str; 6] = [
    "door",
    "button",
    "lever",
    "fence_gate",
    "bell",
    "ender_chest",
];

pub struct LockedWorld;

macro_rules! always_cancel {
    ($($event:ty),+) => {$(
        impl EventHandler<$event> for LockedWorld {
            async fn handle(&self, _server: Server, event: EventRef<'_, $event>) {
                if let Ok(mut data) = event.get() {
                    data.cancelled = true;
                    let _ = event.set(data);
                }
            }
        }
    )+};
}

always_cancel!(
    BlockBreakEvent,
    BlockPlaceEvent,
    PlayerBucketEmptyEvent,
    PlayerBucketFillEvent
);

impl EventHandler<PlayerInteractEvent> for LockedWorld {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractEvent>) {
        let Ok(mut interaction) = event.get() else {
            return;
        };
        let is_usable = USABLE_BLOCKS
            .iter()
            .any(|block| interaction.block.ends_with(block));
        if interaction.action == InteractAction::RightClickBlock && !is_usable {
            interaction.cancelled = true;
            let _ = event.set(interaction);
        }
    }
}
