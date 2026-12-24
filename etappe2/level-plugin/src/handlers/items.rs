//! Only settled figures move items, and only in ways a checkpoint sees completely.

use std::sync::Arc;

use pumpkin_plugin_api::{
    Screen, Server,
    events::{
        EntityDamageEvent, EntityPickupItemEvent, EventHandler, EventRef, InventoryClickEvent,
        InventoryOpenEvent, PacketReceivedEvent, PlayerDropItemEvent, PlayerInteractEntityEvent,
        PlayerPickupArrowEvent, PlayerRecipeBookClickEvent,
    },
};

use super::account_of;
use crate::{Hub, roster::Phase};

/// The result and the four fields of the crafting grid in the own inventory.
const CRAFTING_SLOTS: std::ops::RangeInclusive<i16> = 0..=4;
const ENDER_CHEST: &str = "ender_chest";
/// Entities that can hold items and are not part of a checkpoint.
const HOLDERS: [&str; 6] = [
    "ItemFrame",
    "ArmorStand",
    "Chest",
    "Hopper",
    "Allay",
    "Donkey",
];

pub struct ItemGuard(pub Arc<Hub>);
pub struct PacketGuard(pub Arc<Hub>);

macro_rules! cancel_when {
    ($event:ty, |$guard:ident, $server:ident, $data:ident| $condition:expr) => {
        impl EventHandler<$event> for ItemGuard {
            async fn handle(&self, $server: Server, event: EventRef<'_, $event>) {
                let Ok(mut $data) = event.get() else { return };
                let $guard = self;
                if $condition {
                    $data.cancelled = true;
                    let _ = event.set($data);
                }
            }
        }
    };
}

cancel_when!(PlayerDropItemEvent, |guard, _server, drop| !guard
    .0
    .roster
    .is_active(&account_of(&drop.player)));
cancel_when!(InventoryClickEvent, |guard, _server, click| {
    let is_crafting = click.window_type.is_none() && CRAFTING_SLOTS.contains(&click.raw_slot);
    is_crafting || !guard.0.roster.is_active(&account_of(&click.player))
});
cancel_when!(EntityPickupItemEvent, |guard, _server, pickup| !guard
    .0
    .roster
    .lock()
    .active_entity(pickup.entity_id));
// Pumpkin lets every sword sweep hit the items on the ground too, until they break.
cancel_when!(EntityDamageEvent, |_guard, _server, damage| {
    let entity = damage.target_world.get_entity_by_id(damage.entity_id);
    entity.is_some_and(|entity| entity.get_item_stack().is_some())
});
cancel_when!(PlayerPickupArrowEvent, |_guard, _server, _arrow| true);
cancel_when!(PlayerRecipeBookClickEvent, |_guard, _server, _click| true);
cancel_when!(InventoryOpenEvent, |_guard, _server, open| {
    let block = open
        .block_pos
        .map(|position| format!("{:?}", open.target_world.get_block(position)));
    !(open.window_type == Some(Screen::Generic9x3)
        && block.is_some_and(|name| name.to_lowercase().contains(ENDER_CHEST)))
});
cancel_when!(PlayerInteractEntityEvent, |guard, server, interaction| {
    let world = guard.0.world(&server);
    let entity = world.map(|world| world.get_entity_by_id(interaction.entity_id));
    entity.ok().flatten().is_some_and(|entity| {
        let kind = format!("{:?}", entity.get_type());
        HOLDERS.iter().any(|holder| kind.contains(holder))
    })
});

/// Drops everything a figure still tries to do after its state was handed over.
impl EventHandler<PacketReceivedEvent> for PacketGuard {
    async fn handle(&self, _server: Server, event: EventRef<'_, PacketReceivedEvent>) {
        if !self.has_frozen_players() {
            return;
        }
        let Ok(mut received) = event.get() else {
            return;
        };
        let account = account_of(&received.player);
        let is_frozen = {
            let presence = self.0.roster.lock();
            let resident = presence.residents.get(&account);
            presence.guests.contains_key(&account)
                || resident.is_some_and(|resident| is_handed_over(&resident.phase))
        };
        if is_frozen {
            received.cancelled = true;
            let _ = event.set(received);
        }
    }
}

impl PacketGuard {
    fn has_frozen_players(&self) -> bool {
        let presence = self.0.roster.lock();
        let mut residents = presence.residents.values();
        !presence.guests.is_empty() || residents.any(|resident| is_handed_over(&resident.phase))
    }
}

const fn is_handed_over(phase: &Phase) -> bool {
    matches!(phase, Phase::AtGate | Phase::Travelling)
}
