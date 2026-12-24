//! Where the room of the test boss is and what it looks like.

use std::ops::RangeInclusive;

use combat_rules::geometry::{Direction, Point};
use pumpkin_plugin_api::{
    common::BlockPos,
    world::{BlockFlags, World, resolve_block_state},
};

/// High above the land, so it neither destroys anything nor needs flat ground.
const FLOOR: i32 = 180;
const CENTER_X: i32 = 0;
const CENTER_Z: i32 = 0;
/// From the centre to the walls.
const HALF_SIZE: i32 = 15;
const HEIGHT: i32 = 8;
const EXIT_HALF_SIZE: i32 = 1;
/// In a corner, so no attack pushes a player there by accident. One block away from the walls.
const EXIT_X: i32 = CENTER_X + HALF_SIZE - EXIT_HALF_SIZE - 1;
const EXIT_Z: i32 = CENTER_Z + HALF_SIZE - EXIT_HALF_SIZE - 1;
const LAMP_DISTANCE: i32 = 5;
const GLOW_HEIGHT: i32 = 3;
const CHUNK_SIZE: i32 = 16;
const BLOCK_CENTER: f64 = 0.5;
const ENTRANCE_DISTANCE: f64 = 10.0;
/// Distance between two players who enter side by side.
const ENTRANCE_GAP: f64 = 2.0;

const FLOOR_BLOCK: &str = "smooth_stone";
const WALL_BLOCK: &str = "stone_bricks";
const LAMP_BLOCK: &str = "sea_lantern";
/// Invisible light, so the marks on the floor and the boss can be seen well.
const GLOW_BLOCK: &str = "light";
const EXIT_BLOCK: &str = "lime_concrete";

pub fn center() -> Point {
    Point::new(
        f64::from(CENTER_X) + BLOCK_CENTER,
        f64::from(FLOOR + 1),
        f64::from(CENTER_Z) + BLOCK_CENTER,
    )
}

/// The players stand in a row at the south wall and look at the boss.
pub fn entrance(index: usize, players: usize) -> Point {
    let aside = (index as f64 - (players - 1) as f64 / 2.0) * ENTRANCE_GAP;
    let middle = center().moved(Direction::SOUTH, ENTRANCE_DISTANCE);
    Point::new(middle.x + aside, middle.y, middle.z)
}

pub fn contains(point: Point) -> bool {
    let (center, half) = (center(), f64::from(HALF_SIZE) + BLOCK_CENTER);
    (point.x - center.x).abs() <= half
        && (point.z - center.z).abs() <= half
        && (center.y - 1.0..=center.y + f64::from(HEIGHT)).contains(&point.y)
}

pub fn is_at_exit(point: Point) -> bool {
    let half = f64::from(EXIT_HALF_SIZE) + BLOCK_CENTER;
    let is_near =
        |coordinate: f64, exit: i32| (coordinate - f64::from(exit) - BLOCK_CENTER).abs() <= half;
    contains(point) && is_near(point.x, EXIT_X) && is_near(point.z, EXIT_Z)
}

/// Building again would be slow, so a finished room stays as it is.
pub async fn build(world: &World) {
    for x in chunks_around(CENTER_X) {
        for z in chunks_around(CENTER_Z) {
            world.load_chunk(x, z, true).await;
        }
    }
    let sign_of_completion = block_position(EXIT_X, FLOOR, EXIT_Z);
    let Some(finished) = resolve_block_state(&minecraft(EXIT_BLOCK), &[]) else {
        return;
    };
    if world.get_block_state_id(sign_of_completion) == finished {
        return;
    }
    for part in parts() {
        let Some(state) = resolve_block_state(&minecraft(part.block), &[]) else {
            continue;
        };
        for x in part.x.clone().step_by(part.step) {
            for y in part.y.clone() {
                for z in part.z.clone().step_by(part.step) {
                    world
                        .set_block_state(
                            block_position(x, y, z),
                            state,
                            BlockFlags::NOTIFY_LISTENERS,
                        )
                        .await;
                }
            }
        }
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

/// The exit comes last, because it tells that the room is finished.
fn parts() -> Vec<Part> {
    let (west, east) = (CENTER_X - HALF_SIZE, CENTER_X + HALF_SIZE);
    let (north, south) = (CENTER_Z - HALF_SIZE, CENTER_Z + HALF_SIZE);
    let top = FLOOR + HEIGHT;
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
        solid(west..=east, FLOOR..=FLOOR, north..=south, FLOOR_BLOCK),
        solid(west..=east, top..=top, north..=south, WALL_BLOCK),
        solid(west..=east, FLOOR..=top, north..=north, WALL_BLOCK),
        solid(west..=east, FLOOR..=top, south..=south, WALL_BLOCK),
        solid(west..=west, FLOOR..=top, north..=south, WALL_BLOCK),
        solid(east..=east, FLOOR..=top, north..=south, WALL_BLOCK),
        grid(top, LAMP_BLOCK),
        grid(FLOOR + GLOW_HEIGHT, GLOW_BLOCK),
        solid(
            EXIT_X - EXIT_HALF_SIZE..=EXIT_X + EXIT_HALF_SIZE,
            FLOOR..=FLOOR,
            EXIT_Z - EXIT_HALF_SIZE..=EXIT_Z + EXIT_HALF_SIZE,
            EXIT_BLOCK,
        ),
    ]
}

const fn chunks_around(center: i32) -> RangeInclusive<i32> {
    (center - HALF_SIZE).div_euclid(CHUNK_SIZE)..=(center + HALF_SIZE).div_euclid(CHUNK_SIZE)
}

const fn block_position(x: i32, y: i32, z: i32) -> BlockPos {
    BlockPos { x, y, z }
}

fn minecraft(block: &str) -> String {
    format!("minecraft:{block}")
}
