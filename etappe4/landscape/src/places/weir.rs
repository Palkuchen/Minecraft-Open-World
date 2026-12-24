use crate::{
    blocks::{FALLING_WATER, WATER},
    noise::Noise,
    terrain::{
        Terrain,
        river::{STEPS, Step, WATERFALL},
    },
    volume::Volume,
};

const THICKNESS: i32 = 2;
const REACH: i32 = 9;
const FOUNDATION: i32 = 5;
/// The first block next to the source, before the water falls.
const EDGE_WATER: &str = "water[level=1]";

/// Holds back the upper water with a wall. Through a notch it falls to the lower level.
pub fn build_all(terrain: &Terrain, volume: &mut Volume) {
    for step in STEPS {
        build(terrain, volume, step);
    }
}

fn build(terrain: &Terrain, volume: &mut Volume, step: &Step) {
    let natural = step.above == WATERFALL.above;
    let noise = terrain.noise.fork(50);
    for dz in -REACH..=REACH {
        let z = step.z + dz;
        for x in step.x..step.x + THICKNESS {
            for y in step.below - FOUNDATION..=step.above {
                volume.set(x, y, z, stone(noise, natural, x, y, z));
            }
            if dz.abs() <= notch(natural) {
                volume.set(x, step.above, z, WATER);
            } else if dz.abs() <= 5 {
                volume.set(x, step.above + 1, z, "air");
            }
        }
        if dz.abs() <= notch(natural) {
            let x = step.x - 1;
            volume.set(x, step.above, z, EDGE_WATER);
            for y in step.below + 1..step.above {
                volume.set(x, y, z, FALLING_WATER);
            }
            volume.set(x, step.below, z, WATER);
        } else if natural {
            build_crag(volume, noise, step, z);
        }
    }
}

/// Rough ledges beside the waterfall, wider at the foot.
fn build_crag(volume: &mut Volume, noise: Noise, step: &Step, z: i32) {
    let height = f64::from(step.above - step.below);
    for y in step.below - 1..=step.above {
        let left = f64::from(step.above - y) / height;
        let rough = noise
            .fork(1)
            .smooth(f64::from(z) * 1.7, f64::from(y) * 0.9, 4.0);
        let depth = (1.2 + 2.6 * left + 2.4 * rough).round() as i32;
        for x in step.x - depth..step.x {
            volume.set(x, y, z, stone(noise, true, x, y, z));
        }
        let top = (step.x - depth, y + 1);
        if depth > 0 && noise.fork(2).chance(z, y) < 0.4 && volume.is_air(top.0, top.1, z) {
            volume.set(top.0, y, z, "moss_block");
            volume.set(top.0, top.1, z, "moss_carpet");
        }
    }
}

fn notch(natural: bool) -> i32 {
    if natural { 2 } else { 1 }
}

fn stone(noise: Noise, natural: bool, x: i32, y: i32, z: i32) -> &'static str {
    let grain = noise.chance(x * 71 + y, z);
    match () {
        () if natural && grain < 0.6 => "stone",
        () if natural && grain < 0.85 => "andesite",
        () if grain < 0.45 => "mossy_stone_bricks",
        () if grain < 0.8 => "stone_bricks",
        () if grain < 0.9 => "cracked_stone_bricks",
        () => "mossy_cobblestone",
    }
}
