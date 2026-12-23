use pumpkin_plugin_api::{
    GameRule, GameRuleValue, Result, Server, common::BlockPos, host::world::BlockFlags,
};

use crate::level::{FLOOR_Y, GATE_HALF_WIDTH, GATE_HEIGHT, Level};

const FRAME_BLOCK: &str = "minecraft:smooth_quartz";
const LIGHT_BLOCK: &str = "minecraft:sea_lantern";

pub async fn build(server: &Server, level: &Level) -> Result<()> {
    let world = server
        .get_all_worlds()
        .into_iter()
        .next()
        .ok_or("the server has no world")?;
    world.set_game_rule(GameRule::SpawnMobs, GameRuleValue::Bool(false));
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
