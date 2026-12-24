use combat_rules::fighter::MoveKeys;
use pumpkin_plugin_api::{
    Server,
    events::{
        EventHandler, EventRef, PlayerAnimationEvent, PlayerInputEvent, PlayerSwapHandsEvent,
    },
};

use super::Handler;
use crate::{convert::age_of_world, fighters::weapon_item};

const FORWARD: u8 = 1;
const BACKWARD: u8 = 1 << 1;
const LEFT: u8 = 1 << 2;
const RIGHT: u8 = 1 << 3;
const BINARY: u32 = 2;

/// The swap key dodges while the weapon is in the hand.
impl EventHandler<PlayerSwapHandsEvent> for Handler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerSwapHandsEvent>) {
        let Ok(mut swap) = event.get() else { return };
        if !weapon_item::is_held_by(&swap.player).await {
            return;
        }
        let now = age_of_world(&swap.player);
        self.0.fighters.dodge(&swap.player, now);
        swap.cancelled = true;
        let _ = event.set(swap);
    }
}

impl EventHandler<PlayerInputEvent> for Handler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInputEvent>) {
        let Ok(input) = event.get() else { return };
        // Pumpkin passes the keys as the binary digits of the packet.
        let Ok(bits) = u8::from_str_radix(&input.input, BINARY) else {
            return;
        };
        let is_pressed = |key: u8| bits & key != 0;
        self.0.fighters.with(&input.player, |combatant| {
            combatant.keys = MoveKeys {
                forward: is_pressed(FORWARD),
                backward: is_pressed(BACKWARD),
                left: is_pressed(LEFT),
                right: is_pressed(RIGHT),
            };
        });
    }
}

impl EventHandler<PlayerAnimationEvent> for Handler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerAnimationEvent>) {
        let Ok(swing) = event.get() else { return };
        let now = age_of_world(&swing.player);
        self.0
            .fighters
            .with(&swing.player, |combatant| combatant.open_swing = Some(now));
    }
}
