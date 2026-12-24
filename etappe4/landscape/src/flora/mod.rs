mod plants;
mod shapes;
mod trees;

use crate::{
    noise::{Noise, ramp},
    terrain::{Terrain, river::SEA_LEVEL},
    town,
    volume::{HALF, Volume},
};
pub use shapes::{blob, limb};
use trees::Tree;

const CELL: i32 = 5;
const TREE_LINE: i32 = 122;
const TRAIL_CLEARANCE: f64 = 4.5;
/// Towards the river mouth nothing stands between the valley and the sun.
const OPEN_VIEW_WEST: f64 = -122.0;
const OPEN_VIEW_WIDTH: f64 = 16.0;
const GROVE_SCALE: f64 = 42.0;

/// Every circle stays free of trees: buildings, and views that should stay open.
pub struct Clearing {
    pub center: (i32, i32),
    pub radius: f64,
}

pub fn grow(terrain: &Terrain, volume: &mut Volume, clearings: &[Clearing]) {
    let noise = terrain.noise.fork(30);
    let cells = HALF / CELL;
    for cell_z in -cells..cells {
        for cell_x in -cells..cells {
            let x = cell_x * CELL + noise.between(cell_x, cell_z, 0, CELL - 1);
            let z = cell_z * CELL + noise.fork(1).between(cell_x, cell_z, 0, CELL - 1);
            if !has_room(terrain, x, z, clearings) {
                continue;
            }
            if let Some(tree) = choose(terrain, noise, x, z) {
                tree.grow(volume, noise.fork(2), (x, terrain.ground(x, z) + 1, z));
            }
        }
    }
    plants::grow(terrain, volume);
}

fn has_room(terrain: &Terrain, x: i32, z: i32, clearings: &[Clearing]) -> bool {
    let column = terrain.at(x, z);
    let blocked = clearings.iter().any(|clearing| {
        f64::from(x - clearing.center.0).hypot(f64::from(z - clearing.center.1)) < clearing.radius
    });
    column.water.is_none()
        && column.ground > SEA_LEVEL + 2
        && column.ground < TREE_LINE
        && column.trail > TRAIL_CLEARANCE
        && column.reach.shore > 2.0
        && terrain.steepness(x, z) < 5
        && !town::contains(x, z)
        && !blocked
}

fn choose(terrain: &Terrain, noise: Noise, x: i32, z: i32) -> Option<Tree> {
    let column = terrain.at(x, z);
    let (px, pz) = (f64::from(x), f64::from(z));
    let grove = noise.fork(3).layered(px, pz, GROVE_SCALE, 2);
    let luck = noise.fork(4).chance(x, z);
    let kind = noise.fork(5).chance(x, z);
    let height = f64::from(column.ground);

    if px < OPEN_VIEW_WEST && column.reach.shore < OPEN_VIEW_WIDTH {
        return None;
    }
    if column.reach.shore < 7.0 && column.reach.level > SEA_LEVEL {
        return (luck < 0.08).then_some(if kind < 0.6 {
            Tree::Willow
        } else {
            Tree::Poplar
        });
    }
    if px < -150.0 {
        return (luck < 0.05 + 0.25 * ramp(grove, 0.0, 0.5)).then_some(Tree::WindBent);
    }
    let northern = ramp(-pz + height * 0.8, 130.0, 190.0);
    if kind < northern {
        return (luck < 0.18 + 0.5 * ramp(grove, -0.2, 0.4)).then_some(Tree::Spruce);
    }
    let meadow = ramp(column.reach.shore, 24.0, 60.0);
    let density = (0.05 + 0.75 * ramp(grove, -0.05, 0.35)) * (0.12 + 0.88 * meadow);
    (luck < density).then(|| match noise.fork(6).smooth(px, pz, 60.0) + kind * 0.5 {
        ..0.0 => Tree::Birch,
        0.0..0.3 => Tree::Poplar,
        0.3..0.48 => Tree::Oak,
        _ => Tree::GoldenOak,
    })
}
