use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard, PoisonError},
};

use combat_rules::Tick;
use pumpkin_plugin_api::{Player, Server};

use super::{Blow, combatant::Combatant, display, weapon_item};
use crate::convert::{age_of_world, player_entity_id, player_key};

const HELD_CHECK_INTERVAL: Tick = 4;

/// Everybody who takes part in combat, by player.
#[derive(Default)]
pub struct Fighters(Mutex<HashMap<String, Combatant>>);

impl Fighters {
    pub fn with<T>(&self, player: &Player, act: impl FnOnce(&mut Combatant) -> T) -> T {
        let entity_id = player_entity_id(player);
        let mut combatants = self.lock();
        let combatant = combatants
            .entry(player_key(player))
            .or_insert_with(|| Combatant::new(entity_id));
        // A player gets a new entity after a respawn.
        combatant.entity_id = entity_id;
        act(combatant)
    }

    pub fn blow_of<T>(&self, attacker: i32, act: impl FnOnce(&mut Blow) -> T) -> Option<T> {
        self.lock()
            .values_mut()
            .find(|combatant| combatant.entity_id == attacker)
            .and_then(|combatant| combatant.blow.as_mut())
            .map(act)
    }

    pub fn is_being_hit(&self, entity_id: i32) -> bool {
        self.lock()
            .values()
            .any(|combatant| combatant.entity_id == entity_id && combatant.hit_by.is_some())
    }

    pub fn forget(&self, player: &Player) {
        self.lock().remove(&player_key(player));
    }

    pub async fn tick(&self, server: &Server) {
        for player in server.get_all_players() {
            let now = age_of_world(&player);
            self.with(&player, |combatant| combatant.settle_swing(now));
            if now % HELD_CHECK_INTERVAL == 0 && weapon_item::is_held_by(&player).await {
                self.with(&player, |combatant| {
                    display::refresh(&player, combatant, now)
                });
            }
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Combatant>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
