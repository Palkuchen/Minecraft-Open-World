use std::sync::Arc;

use pumpkin_plugin_api::{
    Context, EventPriority,
    events::{
        BlockBreakEvent, BlockPlaceEvent, EntityDamageByEntityEvent, EntityDamageEvent,
        EntityDeathEvent, EntityPickupItemEvent, EventHandler, EventKind, InventoryClickEvent,
        InventoryOpenEvent, PacketReceivedEvent, PlayerBucketEmptyEvent, PlayerBucketFillEvent,
        PlayerChatEvent, PlayerDeathEvent, PlayerDropItemEvent, PlayerInteractEntityEvent,
        PlayerInteractEvent, PlayerJoinEvent, PlayerLeaveEvent, PlayerLoginEvent, PlayerMoveEvent,
        PlayerPickupArrowEvent, PlayerRecipeBookClickEvent, PlayerRespawnEvent, ServerTickEndEvent,
        ServerTickStartEvent,
    },
};

use crate::{
    Hub,
    handlers::{
        combat::{AttackerLog, HitLog},
        death::{PlayerDeath, Respawn, StandInDeath},
        items::{ItemGuard, PacketGuard},
        locked_world::{LockedBlocks, LockedWorld},
        peace::Peace,
        presence::{Gate, Join, Leave, Login},
        social::Chat,
        tick::{TickEnd, TickStart},
    },
};

pub fn register(context: &Context, hub: &Arc<Hub>) {
    let hub = || Arc::clone(hub);
    on::<ServerTickStartEvent, _>(context, TickStart(hub()));
    on::<ServerTickEndEvent, _>(context, TickEnd(hub()));
    on::<PlayerLoginEvent, _>(context, Login(hub()));
    on::<PlayerJoinEvent, _>(context, Join(hub()));
    on::<PlayerLeaveEvent, _>(context, Leave(hub()));
    on::<PlayerMoveEvent, _>(context, Gate(hub()));
    on::<PlayerInteractEntityEvent, _>(context, Peace(hub()));
    on::<EntityDamageByEntityEvent, _>(context, Peace(hub()));
    on::<EntityDamageEvent, _>(context, HitLog(hub()));
    on::<EntityDamageByEntityEvent, _>(context, AttackerLog(hub()));
    on::<PlayerDeathEvent, _>(context, PlayerDeath(hub()));
    on::<EntityDeathEvent, _>(context, StandInDeath(hub()));
    on::<PlayerRespawnEvent, _>(context, Respawn(hub()));
    on::<PlayerChatEvent, _>(context, Chat(hub()));
    on::<PacketReceivedEvent, _>(context, PacketGuard(hub()));
    on::<PlayerDropItemEvent, _>(context, ItemGuard(hub()));
    on::<InventoryClickEvent, _>(context, ItemGuard(hub()));
    on::<InventoryOpenEvent, _>(context, ItemGuard(hub()));
    on::<EntityPickupItemEvent, _>(context, ItemGuard(hub()));
    on::<EntityDamageEvent, _>(context, ItemGuard(hub()));
    on::<PlayerPickupArrowEvent, _>(context, ItemGuard(hub()));
    on::<PlayerRecipeBookClickEvent, _>(context, ItemGuard(hub()));
    on::<PlayerInteractEntityEvent, _>(context, ItemGuard(hub()));
    if hub().level.is_locked {
        lock_world(context);
        on::<PlayerInteractEvent, _>(context, LockedBlocks(hub()));
    }
}

fn lock_world(context: &Context) {
    on::<BlockBreakEvent, _>(context, LockedWorld);
    on::<BlockPlaceEvent, _>(context, LockedWorld);
    on::<PlayerBucketEmptyEvent, _>(context, LockedWorld);
    on::<PlayerBucketFillEvent, _>(context, LockedWorld);
}

/// The server always waits for the handler, because every one of them guards or records a state.
fn on<E: EventKind + 'static, H: EventHandler<E>>(context: &Context, handler: H) {
    context.register_event_handler::<E, H>(handler, EventPriority::Highest, true);
}
