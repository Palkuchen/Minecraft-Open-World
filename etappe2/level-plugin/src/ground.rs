//! Items lying in the world. Their chunks stay loaded, so that none of them is out of sight.

use std::{
    collections::HashSet,
    mem,
    sync::{Mutex, MutexGuard, PoisonError},
};

use figures::item::GroundItem;
use pumpkin_plugin_api::world::World;

use crate::{
    chunks::{ChunkPosition, chunk_at},
    convert::{capture::capture_ground_item, restore::restore_item},
};

/// Saved items that are not placed in the world yet, because their chunk is not loaded.
pub struct Ground {
    asleep: Mutex<Vec<GroundItem>>,
}

impl Ground {
    pub const fn new(items: Vec<GroundItem>) -> Self {
        Self {
            asleep: Mutex::new(items),
        }
    }

    /// Reads the world while no tick is running and returns everything that lies there.
    pub async fn capture(&self, world: &World) -> Result<Vec<GroundItem>, String> {
        let mut items = self.lock().clone();
        for entity in world.get_entities() {
            items.extend(capture_ground_item(&entity).await?);
        }
        Ok(items)
    }

    pub fn chunks_in_use(&self, items: &[GroundItem]) -> HashSet<ChunkPosition> {
        let asleep = self.lock();
        let is_awake = |item: &&GroundItem| asleep.iter().all(|other| other.key != item.key);
        items
            .iter()
            .filter(is_awake)
            .map(|item| chunk_at(item.x, item.z))
            .collect()
    }

    /// Places saved items as soon as their chunk is there.
    pub async fn wake(&self, world: &World) {
        for item in self.take_ready(world) {
            let Some(stack) = restore_item(&item.item) else {
                tracing::error!("unreadable item on the ground: {}", item.key);
                self.lock().push(item);
                continue;
            };
            world.drop_item((item.x, item.y, item.z), stack).await;
        }
    }

    fn take_ready(&self, world: &World) -> Vec<GroundItem> {
        let mut asleep = self.lock();
        let is_ready = |item: &GroundItem| {
            let (x, z) = chunk_at(item.x, item.z);
            world.is_chunk_loaded(x, z)
        };
        let (ready, waiting) = mem::take(&mut *asleep).into_iter().partition(is_ready);
        *asleep = waiting;
        ready
    }

    fn lock(&self) -> MutexGuard<'_, Vec<GroundItem>> {
        self.asleep.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
