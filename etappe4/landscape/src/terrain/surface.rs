use super::{Terrain, river::SEA_LEVEL};
use crate::{
    blocks::{WATER, slab},
    noise::Noise,
    town,
    volume::{Volume, columns},
};

const SOIL_DEPTH: i32 = 4;
const STEEP: i32 = 5;
const BEACH_TOP: i32 = SEA_LEVEL + 2;
const TREE_LINE: i32 = 118;

pub fn build(terrain: &Terrain, volume: &mut Volume) {
    let (stone, water) = (volume.id("stone"), volume.id(WATER));
    columns(|x, z| {
        let column = terrain.at(x, z);
        for y in 0..column.ground - SOIL_DEPTH {
            volume.set_id(x, y, z, stone);
        }
        let (top, below) = layers(terrain, x, z);
        for y in column.ground - SOIL_DEPTH..column.ground {
            volume.set(x, y, z, below);
        }
        volume.set(x, column.ground, z, top);
        for y in column.ground + 1..=column.water.unwrap_or(0) {
            volume.set_id(x, y, z, water);
        }
    });
    build_decks(terrain, volume);
}

fn layers(terrain: &Terrain, x: i32, z: i32) -> (&'static str, &'static str) {
    let column = terrain.at(x, z);
    let grain = terrain.noise.fork(20).chance(x, z);
    let patch = terrain
        .noise
        .fork(21)
        .smooth(f64::from(x), f64::from(z), 14.0);
    if column.water.is_some() {
        let inland = column.ground >= SEA_LEVEL - 3 && column.reach.shore < 40.0;
        return match () {
            () if inland && patch > 0.1 => ("mud", "dirt"),
            () if patch < -0.25 => ("gravel", "stone"),
            () if inland && grain < 0.2 => ("clay", "dirt"),
            () => ("sand", "sand"),
        };
    }
    if terrain.on_trail(x, z) {
        return (trail_block(grain), "dirt");
    }
    if town::contains(x, z) {
        return ("grass_block[snowy=false]", "dirt");
    }
    let steepness = terrain.steepness(x, z);
    if steepness >= STEEP || column.ground > TREE_LINE {
        return (rock(terrain.noise, x, column.ground, z), "stone");
    }
    if column.ground <= BEACH_TOP && column.reach.shore > 6.0 {
        return if patch < -0.3 {
            ("gravel", "gravel")
        } else {
            ("sand", "sandstone")
        };
    }
    if steepness == STEEP - 1 && grain < 0.5 {
        return (rock(terrain.noise, x, column.ground, z), "stone");
    }
    if column.reach.shore < 3.0 && grain < 0.25 {
        return ("mud", "dirt");
    }
    ("grass_block[snowy=false]", "dirt")
}

fn trail_block(grain: f64) -> &'static str {
    match grain {
        0.0..0.68 => "dirt_path",
        0.68..0.84 => "coarse_dirt",
        0.84..0.94 => "gravel",
        _ => "grass_block[snowy=false]",
    }
}

/// Bands follow the height, so cliffs look layered.
fn rock(noise: Noise, x: i32, y: i32, z: i32) -> &'static str {
    let wave = noise.fork(22).smooth(f64::from(x), f64::from(z), 30.0) * 5.0;
    let grain = noise.fork(23).chance(x * 31 + y, z);
    match (f64::from(y) + wave).rem_euclid(13.0) + grain * 1.6 {
        0.0..5.0 => "stone",
        5.0..7.5 => "andesite",
        7.5..9.0 => "tuff",
        9.0..10.0 => "mossy_cobblestone",
        _ => "stone",
    }
}

/// Wooden bridges where a path crosses the river.
fn build_decks(terrain: &Terrain, volume: &mut Volume) {
    const HALF_WIDTH: i32 = 2;
    for trail in &terrain.trails {
        for (index, (x, z)) in trail.route.samples.iter().enumerate() {
            let (x, z) = (x.round() as i32, z.round() as i32);
            let height = trail.profile[index].round() as i32;
            if terrain.is_land(x, z) {
                continue;
            }
            for dx in -HALF_WIDTH..=HALF_WIDTH {
                for dz in -1..=1 {
                    if !terrain.is_land(x + dx, z + dz) {
                        volume.set(x + dx, height, z + dz, "spruce_planks");
                        volume.set(x + dx, height - 1, z + dz, &slab("spruce_slab", "top"));
                    }
                }
            }
            for side in [-HALF_WIDTH, HALF_WIDTH] {
                if volume.kind(x + side, height, z) == "spruce_planks" {
                    volume.set(x + side, height + 1, z, "spruce_fence");
                }
            }
        }
    }
}
