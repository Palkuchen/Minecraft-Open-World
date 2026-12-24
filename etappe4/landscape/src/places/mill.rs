use crate::{
    blocks::{log, slab},
    terrain::{Terrain, river::OLD_LOCK},
    town::House,
    volume::Volume,
};

pub const CENTER: (i32, i32) = (OLD_LOCK.x - 3, OLD_LOCK.z + 13);
const WHEEL_RADIUS: i32 = 5;
const WHEEL_Z: i32 = OLD_LOCK.z + 7;
const GATE_WIDTH: i32 = 6;

/// The old lock with its broken gate, and the mill that still runs beside it.
pub fn build(terrain: &Terrain, volume: &mut Volume) {
    build_house(terrain, volume);
    build_wheel(volume);
    build_broken_gate(volume);
}

fn build_house(terrain: &Terrain, volume: &mut Volume) {
    let ground = terrain.ground(CENTER.0, CENTER.1).max(OLD_LOCK.below + 2);
    let (west, east) = (CENTER.0 - 4, CENTER.0 + 4);
    let (north, south) = (WHEEL_Z + 2, WHEEL_Z + 10);
    volume.fill(
        (west, OLD_LOCK.below - 2, north),
        (east, ground, south),
        "cobblestone",
    );
    House {
        west,
        east,
        north,
        south,
        ground,
        style: 0,
    }
    .build(volume);
}

/// Stands in a side channel, half in the water.
fn build_wheel(volume: &mut Volume) {
    let (x, y) = (OLD_LOCK.x - 6, OLD_LOCK.below + 3);
    let reach = WHEEL_RADIUS + 1;
    for z in WHEEL_Z - 1..=WHEEL_Z + 1 {
        volume.fill(
            (x - reach, y - reach - 1, z),
            (x + reach, y - reach - 1, z),
            "stone_bricks",
        );
        volume.fill(
            (x - reach, y - reach, z),
            (x + reach, OLD_LOCK.below, z),
            "water[level=0]",
        );
        volume.fill(
            (x - reach, OLD_LOCK.below + 1, z),
            (x + reach, y + reach, z),
            "air",
        );
    }
    for dx in -WHEEL_RADIUS..=WHEEL_RADIUS {
        for dy in -WHEEL_RADIUS..=WHEEL_RADIUS {
            let distance = f64::from(dx).hypot(f64::from(dy));
            let on_rim =
                (f64::from(WHEEL_RADIUS) - 1.0..f64::from(WHEEL_RADIUS) + 0.4).contains(&distance);
            let on_spoke =
                distance < f64::from(WHEEL_RADIUS) && (dx == 0 || dy == 0 || dx.abs() == dy.abs());
            if on_rim {
                volume.set(x + dx, y + dy, WHEEL_Z, "spruce_planks");
            } else if on_spoke {
                volume.set(x + dx, y + dy, WHEEL_Z, "stripped_spruce_wood[axis=x]");
            }
        }
    }
    volume.fill(
        (x, y, WHEEL_Z - 1),
        (x, y, WHEEL_Z + 2),
        &log("dark_oak_log", "z"),
    );
}

fn build_broken_gate(volume: &mut Volume) {
    let x = OLD_LOCK.x - 9;
    let base = OLD_LOCK.below - 3;
    for side in [-1, 1] {
        let z = OLD_LOCK.z + side * GATE_WIDTH;
        volume.fill(
            (x - 1, base, z - 1),
            (x + 1, OLD_LOCK.above + 1, z + 1),
            "mossy_stone_bricks",
        );
        volume.set(
            x,
            OLD_LOCK.above + 2,
            z,
            "lantern[hanging=false,waterlogged=false]",
        );
    }
    for dz in 1 - GATE_WIDTH + 1..=-1 {
        let top = OLD_LOCK.above - 1 - (dz + GATE_WIDTH) / 2;
        for y in base..=top {
            let block = if y % 3 == 0 {
                "dark_oak_planks"
            } else {
                "spruce_planks"
            };
            volume.set(x + (dz + GATE_WIDTH) / 2, y, OLD_LOCK.z + dz, block);
        }
        volume.set(
            x + (dz + GATE_WIDTH) / 2,
            top + 1,
            OLD_LOCK.z + dz,
            &slab("mossy_stone_brick_slab", "bottom"),
        );
    }
}
