use std::{
    collections::HashSet,
    sync::{Mutex, PoisonError},
};

use pumpkin_plugin_api::world::World;

const CHUNK_WIDTH: f64 = 16.0;

pub type ChunkPosition = (i32, i32);

pub fn chunk_at(x: f64, z: f64) -> ChunkPosition {
    let chunk = |coordinate: f64| (coordinate / CHUNK_WIDTH).floor() as i32;
    (chunk(x), chunk(z))
}

pub fn chunks_around((x, z): ChunkPosition) -> impl Iterator<Item = ChunkPosition> {
    (-1..=1).flat_map(move |dx| (-1..=1).map(move |dz| (x + dx, z + dz)))
}

/// Keeps chunks loaded that nobody is near to, and only lets go of those it holds itself.
#[derive(Default)]
pub struct ChunkHold(Mutex<HashSet<ChunkPosition>>);

impl ChunkHold {
    pub fn hold_exactly(&self, world: &World, wanted: &HashSet<ChunkPosition>) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.retain(|&(x, z)| {
            let keep = wanted.contains(&(x, z));
            if !keep {
                world.set_chunk_force_loaded(x, z, false);
            }
            keep
        });
        for &(x, z) in wanted {
            if !world.is_chunk_force_loaded(x, z) {
                world.set_chunk_force_loaded(x, z, true);
                held.insert((x, z));
            }
        }
    }
}
