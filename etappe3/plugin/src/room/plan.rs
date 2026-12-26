//! Where the room of the test boss is and what it looks like.

use std::ops::RangeInclusive;

use combat_rules::geometry::{Direction, Point};
use plugin_chunks::{ChunkPosition, chunk_at, keep_loaded};
use pumpkin_plugin_api::{
    common::BlockPos,
    world::{BlockFlags, World, resolve_block_state},
};

use crate::settings;

/// High above the land, so it neither destroys anything nor needs flat ground.
const USUAL_PLACE: [i32; 3] = [0, 180, 0];
const SETTING: &str = "BOSS_ROOM";
/// From the centre to the walls.
const HALF_SIZE: i32 = 15;
const HEIGHT: i32 = 8;
const EXIT_HALF_SIZE: i32 = 1;
/// From the centre along both axes. In a corner, so no attack pushes a player there by accident,
/// and one block away from the walls.
const EXIT_DISTANCE: i32 = HALF_SIZE - EXIT_HALF_SIZE - 1;
const LAMP_DISTANCE: i32 = 5;
const GLOW_HEIGHT: i32 = 3;
const BLOCK_CENTER: f64 = 0.5;
const ENTRANCE_DISTANCE: f64 = 10.0;
/// Distance between two players who enter side by side.
const ENTRANCE_GAP: f64 = 2.0;

const AIR_BLOCK: &str = "air";
const FLOOR_BLOCK: &str = "smooth_stone";
const WALL_BLOCK: &str = "stone_bricks";
const LAMP_BLOCK: &str = "sea_lantern";
/// Invisible light, so the marks on the floor and the boss can be seen well.
const GLOW_BLOCK: &str = "light";
const EXIT_BLOCK: &str = "lime_concrete";

/// The middle of the floor.
pub struct Plan {
    x: i32,
    floor: i32,
    z: i32,
}

impl Plan {
    pub fn load() -> Result<Self, String> {
        let [x, floor, z] = settings::numbers(SETTING)?.unwrap_or(USUAL_PLACE);
        Ok(Self { x, floor, z })
    }

    pub fn center(&self) -> Point {
        Point::new(
            f64::from(self.x) + BLOCK_CENTER,
            f64::from(self.floor + 1),
            f64::from(self.z) + BLOCK_CENTER,
        )
    }

    /// The players stand in a row at the south wall and look at the boss.
    pub fn entrance(&self, index: usize, players: usize) -> Point {
        let aside = (index as f64 - (players - 1) as f64 / 2.0) * ENTRANCE_GAP;
        let middle = self.center().moved(Direction::SOUTH, ENTRANCE_DISTANCE);
        Point::new(middle.x + aside, middle.y, middle.z)
    }

    pub fn contains(&self, point: Point) -> bool {
        let (center, half) = (self.center(), f64::from(HALF_SIZE) + BLOCK_CENTER);
        (point.x - center.x).abs() <= half
            && (point.z - center.z).abs() <= half
            && (center.y - 1.0..=center.y + f64::from(HEIGHT)).contains(&point.y)
    }

    pub fn is_at_exit(&self, point: Point) -> bool {
        let half = f64::from(EXIT_HALF_SIZE) + BLOCK_CENTER;
        let is_near = |coordinate: f64, exit: i32| {
            (coordinate - f64::from(exit) - BLOCK_CENTER).abs() <= half
        };
        self.contains(point)
            && is_near(point.x, self.x + EXIT_DISTANCE)
            && is_near(point.z, self.z + EXIT_DISTANCE)
    }

    /// Building again would be slow, so a finished room stays as it is.
    pub async fn build(&self, world: &World) {
        if !keep_loaded(world, &chunks_around(self.x, self.z, HALF_SIZE)) {
            return;
        }
        let sign_of_completion =
            block_position(self.x + EXIT_DISTANCE, self.floor, self.z + EXIT_DISTANCE);
        let Some(finished) = resolve_block_state(&minecraft(EXIT_BLOCK), &[]) else {
            return;
        };
        if world.get_block_state_id(sign_of_completion) == finished {
            return;
        }
        for part in self.parts() {
            part.build(world).await;
        }
    }

    /// The exit comes last, because it tells that the room is finished.
    fn parts(&self) -> Vec<Part> {
        let (west, east) = (self.x - HALF_SIZE, self.x + HALF_SIZE);
        let (north, south) = (self.z - HALF_SIZE, self.z + HALF_SIZE);
        let (floor, top) = (self.floor, self.floor + HEIGHT);
        let (exit_x, exit_z) = (self.x + EXIT_DISTANCE, self.z + EXIT_DISTANCE);
        let solid = |x, y, z, block| Part {
            x,
            y,
            z,
            step: 1,
            block,
        };
        let grid = |y, block| Part {
            x: west + LAMP_DISTANCE..=east - LAMP_DISTANCE,
            y: y..=y,
            z: north + LAMP_DISTANCE..=south - LAMP_DISTANCE,
            step: LAMP_DISTANCE as usize,
            block,
        };
        vec![
            solid(west..=east, floor..=top, north..=south, AIR_BLOCK),
            solid(west..=east, floor..=floor, north..=south, FLOOR_BLOCK),
            solid(west..=east, top..=top, north..=south, WALL_BLOCK),
            solid(west..=east, floor..=top, north..=north, WALL_BLOCK),
            solid(west..=east, floor..=top, south..=south, WALL_BLOCK),
            solid(west..=west, floor..=top, north..=south, WALL_BLOCK),
            solid(east..=east, floor..=top, north..=south, WALL_BLOCK),
            grid(top, LAMP_BLOCK),
            grid(floor + GLOW_HEIGHT, GLOW_BLOCK),
            solid(
                exit_x - EXIT_HALF_SIZE..=exit_x + EXIT_HALF_SIZE,
                floor..=floor,
                exit_z - EXIT_HALF_SIZE..=exit_z + EXIT_HALF_SIZE,
                EXIT_BLOCK,
            ),
        ]
    }
}

struct Part {
    x: RangeInclusive<i32>,
    y: RangeInclusive<i32>,
    z: RangeInclusive<i32>,
    /// Horizontal distance between two blocks.
    step: usize,
    block: &'static str,
}

impl Part {
    /// Skips blocks that are already right, such as the air of a room above the land.
    async fn build(&self, world: &World) {
        let Some(state) = resolve_block_state(&minecraft(self.block), &[]) else {
            return;
        };
        for x in self.x.clone().step_by(self.step) {
            for y in self.y.clone() {
                for z in self.z.clone().step_by(self.step) {
                    let position = block_position(x, y, z);
                    if world.get_block_state_id(position) != state {
                        world
                            .set_block_state(position, state, BlockFlags::NOTIFY_LISTENERS)
                            .await;
                    }
                }
            }
        }
    }
}

pub fn chunks_around(x: i32, z: i32, radius: i32) -> Vec<ChunkPosition> {
    let (first_x, first_z) = chunk_at(x - radius, z - radius);
    let (last_x, last_z) = chunk_at(x + radius, z + radius);
    (first_x..=last_x)
        .flat_map(|chunk_x| (first_z..=last_z).map(move |chunk_z| (chunk_x, chunk_z)))
        .collect()
}

const fn block_position(x: i32, y: i32, z: i32) -> BlockPos {
    BlockPos { x, y, z }
}

fn minecraft(block: &str) -> String {
    format!("minecraft:{block}")
}
