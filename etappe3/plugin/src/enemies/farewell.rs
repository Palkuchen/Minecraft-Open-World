use std::sync::{Mutex, PoisonError};

use combat_rules::Tick;
use pumpkin_plugin_api::{
    Player,
    java_packets::{CRemoveEntities, ClientboundPacket},
    world::World,
};

/// By then Pumpkin has finished the tick in which the entity disappeared.
const DELAY: Tick = 2;

struct Removed {
    at: Tick,
    ids: Vec<i32>,
}

/// Pumpkin may show an entity again to a moving player while a plugin removes it, and then never
/// takes it back. So every client is told a second time a little later.
#[derive(Default)]
pub struct Farewell(Mutex<Vec<Removed>>);

impl Farewell {
    pub fn remove(&self, world: &World, ids: Vec<i32>) {
        for id in &ids {
            if let Some(entity) = world.get_entity_by_id(*id) {
                entity.remove();
            }
        }
        if !ids.is_empty() {
            let at = world.get_world_age();
            self.lock().push(Removed { at, ids });
        }
    }

    pub async fn repeat(&self, players: &[Player], now: Tick) {
        let due: Vec<i32> = self
            .lock()
            .extract_if(.., |removed| now >= removed.at + DELAY)
            .flat_map(|removed| removed.ids)
            .collect();
        if due.is_empty() {
            return;
        }
        for client in players.iter().filter_map(Player::as_java) {
            let packet = CRemoveEntities {
                entity_ids: due.clone(),
            };
            client
                .send_packet(ClientboundPacket::CRemoveEntities(packet))
                .await;
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Removed>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
