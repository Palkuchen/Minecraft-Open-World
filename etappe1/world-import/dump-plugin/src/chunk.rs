use std::collections::HashMap;

use dump_format::{BlockEntityDump, CHUNK_WIDTH, ChunkDump, EntityDump, Runs};
use pumpkin_plugin_api::{
    Result,
    common::BlockPos,
    world::{Chunk, Entity, World},
};

use crate::blocks::StateNames;

const WIDTH: i32 = CHUNK_WIDTH as i32;

pub fn dump(world: &World, x: i32, z: i32, names: &mut StateNames) -> Result<ChunkDump> {
    let chunk = world
        .get_chunk(x, z)
        .ok_or_else(|| format!("chunk {x} {z} is not loaded"))?;
    let mut palette = Vec::new();
    let mut indices: HashMap<u16, u32> = HashMap::new();
    let mut runs = Runs::default();
    let mut block_entities = Vec::new();
    for y in world.get_min_y()..world.get_max_y() {
        for local_z in 0..WIDTH {
            for local_x in 0..WIDTH {
                let id = chunk.get_block_state_id(BlockPos {
                    x: local_x,
                    y,
                    z: local_z,
                });
                let info = names.get(id);
                if info.has_block_entity {
                    let pos = (x * WIDTH + local_x, y, z * WIDTH + local_z);
                    block_entities.push(block_entity(world, pos));
                }
                let index = *indices.entry(id).or_insert_with(|| {
                    palette.push(info.name.clone());
                    palette.len() as u32 - 1
                });
                runs.push(index);
            }
        }
    }
    Ok(ChunkDump {
        x,
        z,
        min_y: world.get_min_y(),
        palette,
        blocks: runs.finish(),
        block_entities,
        entities: entities(&chunk),
    })
}

fn block_entity(world: &World, pos: (i32, i32, i32)) -> BlockEntityDump {
    let (x, y, z) = pos;
    BlockEntityDump {
        pos,
        nbt: world.get_block_entity_nbt(BlockPos { x, y, z }),
    }
}

fn entities(chunk: &Chunk) -> Vec<EntityDump> {
    chunk
        .get_entities()
        .iter()
        .map(|entity| EntityDump {
            kind: kind(entity),
            pos: entity.get_position(),
        })
        .collect()
}

/// The API only offers the name of the Rust variant, such as `EntityType::ArmorStand`.
fn kind(entity: &Entity) -> String {
    let name = format!("{:?}", entity.get_type());
    name.rsplit("::").next().unwrap_or(&name).to_lowercase()
}
