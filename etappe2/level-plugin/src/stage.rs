use pumpkin_plugin_api::{
    GameRule, GameRuleValue, Result, Server,
    common::BlockPos,
    host::world::{BlockFlags, WorldSpawnLocation},
};

use crate::level::{FLOOR_Y, GATE_HALF_WIDTH, GATE_HEIGHT, Level};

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
    world.set_spawn_location(spawn_at_arrival(level));
    let side = GATE_HALF_WIDTH + 1;
    let top = FLOOR_Y + GATE_HEIGHT + 1;
    for x in -side..=side {
        for y in FLOOR_Y + 1..=top {
            let is_side = x.abs() == side;
            if !is_side && y != top {
                continue;
            }
            let block = if is_side && y == top {
                LIGHT_BLOCK
            } else {
                FRAME_BLOCK
            };
            let position = BlockPos {
                x,
                y,
                z: level.gate_z,
            };
            world
                .set_block_by_name(position, block.to_owned(), BlockFlags::NOTIFY_LISTENERS)
                .await;
        }
    }
    Ok(())
}

/// Pumpkin sends the ground around the world spawn first. Arriving figures are moved to their
/// place before the rest follows, so the spawn has to share their chunk or they sink in.
fn spawn_at_arrival(level: &Level) -> WorldSpawnLocation {
    WorldSpawnLocation {
        pos: BlockPos {
            x: 0,
            y: FLOOR_Y + 1,
            z: level.arrival_z.floor() as i32,
        },
        yaw: 0.0,
        pitch: 0.0,
    }
}
