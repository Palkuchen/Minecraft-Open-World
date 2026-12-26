//! What the combat plugin tells about fights that the server itself does not understand.

use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard, PoisonError},
};

use plugin_messages::ToLevel;

use crate::Hub;

/// The hit follows at once. Later damage has another cause.
const VALID_TICKS: u64 = 1;

struct Announced {
    enemy: String,
    tick: u64,
}

/// Names of enemies, by the entity they are about to hit.
#[derive(Default)]
pub struct Attackers(Mutex<HashMap<i32, Announced>>);

impl Attackers {
    fn announce(&self, victim: i32, enemy: String, tick: u64) {
        self.lock().insert(victim, Announced { enemy, tick });
    }

    /// Who is behind the damage that this entity takes right now.
    pub fn take(&self, victim: i32, now: u64) -> Option<String> {
        self.lock()
            .remove(&victim)
            .filter(|announced| now - announced.tick <= VALID_TICKS)
            .map(|announced| announced.enemy)
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<i32, Announced>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub fn receive(hub: &Hub, message: ToLevel) {
    let now = hub.clock.now();
    match message {
        ToLevel::Attacked { victim, enemy } => hub.attackers.announce(victim, enemy, now),
        ToLevel::Fought { fighter } => {
            if let Some(resident) = hub.roster.lock().by_entity(fighter) {
                resident.combat.hit_given(now);
            }
        }
    }
}
