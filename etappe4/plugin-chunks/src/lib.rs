//! Loads places nobody is near to.
//!
//! `World::load_chunk` must not be used for that. In Pumpkin it waits forever if the chunk arrives
//! just before it begins to listen, and with it waits the whole server.

use std::{thread, time::Duration};

use pumpkin_plugin_api::world::World;

pub type ChunkPosition = (i32, i32);

const CHUNK_WIDTH: i32 = 16;
const PAUSE: Duration = Duration::from_millis(5);
const ATTEMPTS: u32 = 2000;

pub const fn chunk_at(x: i32, z: i32) -> ChunkPosition {
    (x.div_euclid(CHUNK_WIDTH), z.div_euclid(CHUNK_WIDTH))
}

/// Loads the chunks and keeps them loaded. Returns whether all of them are there.
pub fn keep_loaded(world: &World, chunks: &[ChunkPosition]) -> bool {
    for &(x, z) in chunks {
        world.set_chunk_force_loaded(x, z, true);
    }
    let is_there = |&(x, z): &ChunkPosition| world.is_chunk_loaded(x, z);
    for _ in 0..ATTEMPTS {
        if chunks.iter().all(is_there) {
            return true;
        }
        thread::sleep(PAUSE);
    }
    tracing::error!("these chunks could not be loaded: {chunks:?}");
    false
}
