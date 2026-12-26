use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use combat_rules::Tick;
use pumpkin_plugin_api::{Player, Server};

use super::{Armory, Blow, combatant::Combatant, display, weapon_item};
use crate::convert::{age_of_world, player_entity_id, player_key};

const FULL_FOOD: u8 = 20;
const HELD_CHECK_INTERVAL: Tick = 4;

/// Everybody who takes part in combat, by player.
pub struct Fighters {
    combatants: Mutex<HashMap<String, Combatant>>,
    armory: Armory,
}

impl Fighters {
    pub fn load() -> Result<Self, String> {
        Ok(Self {
            combatants: Mutex::default(),
            armory: Armory::load()?,
        })
    }

    pub const fn armory(&self) -> &Armory {
        &self.armory
    }

    /// One of every weapon into the first slots.
    pub async fn arm_fully(&self, player: &Player) {
        let slots: Vec<_> = (0..).zip(Armory::KEYS).collect();
        self.arm(player, &slots).await;
    }

    pub async fn arm(&self, player: &Player, weapons: &[(u8, &str)]) {
        for (slot, key) in weapons {
            if let Some(weapon) = self.armory.find(key) {
                let item = weapon_item::create(key, weapon).await;
                player.set_inventory_item(*slot, Some(item)).await;
            }
        }
        player.set_health(player.get_max_health());
        player.set_food_level(FULL_FOOD).await;
    }

    /// Notices another weapon in the hand. Returns whether there is one at all.
    pub async fn is_armed(&self, player: &Player, now: Tick) -> bool {
        let held = weapon_item::held_by(player).await;
        let Some(weapon) = held.and_then(|key| self.armory.find(&key)) else {
            return false;
        };
        self.with(player, |combatant| {
            if !Arc::ptr_eq(combatant.fighter.weapon(), weapon) {
                combatant.fighter.draw(now, Arc::clone(weapon));
            }
        });
        true
    }

    pub fn with<T>(&self, player: &Player, act: impl FnOnce(&mut Combatant) -> T) -> T {
        let entity_id = player_entity_id(player);
        let mut combatants = self.lock();
        let combatant = combatants
            .entry(player_key(player))
            .or_insert_with(|| Combatant::new(entity_id, Arc::clone(self.armory.first())));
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
            if now % HELD_CHECK_INTERVAL == 0 && self.is_armed(&player, now).await {
                self.with(&player, |combatant| {
                    display::refresh(&player, combatant, now)
                });
            }
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Combatant>> {
        self.combatants
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
