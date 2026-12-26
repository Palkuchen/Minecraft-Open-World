use plugin_chunks::keep_loaded;
use pumpkin_plugin_api::{
    GameRule, GameRuleValue, Result, Server,
    common::BlockPos,
    host::world::{BlockFlags, WorldSpawnLocation},
    world::World,
};

use crate::{
    chunks::chunk_at,
    gate::{GATE_HEIGHT, Gate},
    level::{Border, Level},
};

const FRAME_BLOCK: &str = "minecraft:smooth_quartz";
/// The plugin takes the belongings of the dead itself and announces deaths on all levels.
const GAME_RULES: [(GameRule, bool); 3] = [
    (GameRule::SpawnMobs, false),
    (GameRule::KeepInventory, true),
    (GameRule::ShowDeathMessages, false),
];
const LIGHT_BLOCK: &str = "minecraft:sea_lantern";

pub async fn build(server: &Server, level: &Level) -> Result<()> {
    let world = server
        .get_all_worlds()
        .into_iter()
        .next()
        .ok_or("the server has no world")?;
    for (rule, value) in GAME_RULES {
        world.set_game_rule(rule, GameRuleValue::Bool(value));
    }
    world.set_spawn_location(spawn_at_arrival(&level.gate));
    if let Some(border) = &level.border {
        draw_border(&world, border);
    }
    if level.gate.has_frame {
        build_frame(&world, &level.gate).await?;
    }
    Ok(())
}

fn draw_border(world: &World, &Border { x, z, size }: &Border) {
    let border = world.get_world_border();
    border.set_center(x, z);
    border.set_size(size);
}

async fn build_frame(world: &World, gate: &Gate) -> Result<()> {
    let side = gate.half_width + 1;
    let ends = [-side, side].map(|aside| gate.block(aside, 0));
    let chunks = ends.map(|BlockPos { x, z, .. }| chunk_at(x.into(), z.into()));
    if !keep_loaded(world, &chunks) {
        return Err("the ground of the gate is missing".to_owned());
    }
    for aside in -side..=side {
        for up in 0..=GATE_HEIGHT {
            let (is_side, is_top) = (aside.abs() == side, up == GATE_HEIGHT);
            let block = match (is_side, is_top) {
                (true, true) => LIGHT_BLOCK,
                (false, false) => continue,
                _ => FRAME_BLOCK,
            };
            world
                .set_block_by_name(
                    gate.block(aside, up),
                    block.to_owned(),
                    BlockFlags::NOTIFY_LISTENERS,
                )
                .await;
        }
    }
    Ok(())
}

/// Pumpkin sends the ground around the world spawn first. Arriving figures are moved to their
/// place before the rest follows, so the spawn has to share their chunk or they sink in.
fn spawn_at_arrival(gate: &Gate) -> WorldSpawnLocation {
    let (x, y, z) = gate.arrival;
    WorldSpawnLocation {
        pos: BlockPos {
            x: x.floor() as i32,
            y: y.floor() as i32,
            z: z.floor() as i32,
        },
        yaw: 0.0,
        pitch: 0.0,
    }
}
