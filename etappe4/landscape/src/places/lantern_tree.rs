use std::f64::consts::TAU;

use crate::{
    blocks::{chain, lantern, stairs},
    flora::{blob, limb},
    noise::Noise,
    terrain::Terrain,
    volume::Volume,
};

const HEIGHT: f64 = 21.0;
const BOUGHS: i32 = 9;
const BOUGH_LENGTH: f64 = 11.0;
const LEAVES: [&str; 5] = [
    "orange_poplar_leaves",
    "yellow_poplar_leaves",
    "orange_poplar_leaves",
    "red_poplar_leaves",
    "yellow_poplar_leaves",
];

/// The oldest tree of the land. Travellers leave a lantern in its branches.
pub fn build(terrain: &Terrain, volume: &mut Volume, (x, z): (i32, i32)) {
    let noise = terrain.noise.fork(53);
    let foot = (
        f64::from(x),
        f64::from(terrain.ground(x, z)) - 2.0,
        f64::from(z),
    );
    build_trunk(volume, foot);
    for bough in 0..BOUGHS {
        grow_bough(volume, noise, foot, bough);
    }
    blob(
        volume,
        noise,
        (foot.0, foot.1 + HEIGHT + 2.0, foot.2),
        (6.0, 4.0),
        &LEAVES,
    );
    build_benches(terrain, volume, (x, z));
}

fn build_trunk(volume: &mut Volume, foot: (f64, f64, f64)) {
    for ring in 0..10 {
        let angle = f64::from(ring) * TAU / 10.0;
        let (dx, dz) = (angle.cos(), angle.sin());
        let root = (foot.0 + dx * 5.5, foot.1 + 1.0, foot.2 + dz * 5.5);
        let knee = (foot.0 + dx * 2.4, foot.1 + 5.0, foot.2 + dz * 2.4);
        let neck = (foot.0 + dx * 1.3, foot.1 + HEIGHT * 0.75, foot.2 + dz * 1.3);
        limb(volume, root, knee, "oak_wood");
        limb(volume, (knee.0, foot.1, knee.2), neck, "oak_wood");
    }
    for (dx, dz) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
        let base = (foot.0 + dx, foot.1, foot.2 + dz);
        limb(volume, base, (base.0, foot.1 + HEIGHT, base.2), "oak_wood");
    }
}

fn grow_bough(volume: &mut Volume, noise: Noise, foot: (f64, f64, f64), bough: i32) {
    let angle = f64::from(bough) * TAU / f64::from(BOUGHS) + noise.chance(bough, 0) * 0.5;
    let length = BOUGH_LENGTH * (0.7 + 0.3 * noise.chance(bough, 1));
    let start = (
        foot.0,
        foot.1 + HEIGHT * (0.55 + 0.05 * f64::from(bough % 4)),
        foot.2,
    );
    let end = (
        start.0 + angle.cos() * length,
        start.1 + 4.0 + 2.0 * noise.chance(bough, 2),
        start.2 + angle.sin() * length,
    );
    limb(volume, start, end, "oak_wood");
    blob(
        volume,
        noise,
        (end.0, end.1 + 1.0, end.2),
        (4.8, 2.8),
        &LEAVES,
    );
    let middle = (
        f64::midpoint(start.0, end.0),
        f64::midpoint(start.1, end.1),
        f64::midpoint(start.2, end.2),
    );
    blob(
        volume,
        noise,
        (middle.0, middle.1 + 2.5, middle.2),
        (3.8, 2.2),
        &LEAVES,
    );
    for (point, slot) in [(end, 3), (middle, 4)] {
        hang_lantern(volume, point, noise.between(bough, slot, 2, 5));
    }
}

fn hang_lantern(volume: &mut Volume, point: (f64, f64, f64), length: i32) {
    let [x, y, z] = [point.0, point.1, point.2].map(|value| value.round() as i32);
    for drop in 1..=length {
        volume.set(x, y - drop, z, &chain());
    }
    volume.set(x, y - length - 1, z, &lantern(true));
}

fn build_benches(terrain: &Terrain, volume: &mut Volume, (x, z): (i32, i32)) {
    for (dx, dz, facing) in [
        (-8, 0, "east"),
        (-8, 1, "east"),
        (0, -8, "south"),
        (1, -8, "south"),
    ] {
        let ground = terrain.ground(x + dx, z + dz);
        volume.set(x + dx, ground + 1, z + dz, &stairs("oak_stairs", facing));
    }
}
