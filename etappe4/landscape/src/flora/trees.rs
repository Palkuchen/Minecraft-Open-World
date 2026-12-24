use std::f64::consts::TAU;

use super::shapes::{blob, limb};
use crate::{blocks::leaves, noise::Noise, volume::Volume};

const GOLD: [&str; 3] = [
    "yellow_poplar_leaves",
    "yellow_poplar_leaves",
    "orange_poplar_leaves",
];
const COPPER: [&str; 4] = [
    "orange_poplar_leaves",
    "orange_poplar_leaves",
    "yellow_poplar_leaves",
    "red_poplar_leaves",
];
const GREEN: [&str; 1] = ["oak_leaves"];
const BIRCH: [&str; 3] = ["birch_leaves", "birch_leaves", "yellow_poplar_leaves"];

#[derive(Clone, Copy)]
pub enum Tree {
    Poplar,
    Birch,
    Oak,
    GoldenOak,
    Spruce,
    Willow,
    WindBent,
}

impl Tree {
    /// `foot` is the lowest block of the trunk.
    pub fn grow(self, volume: &mut Volume, noise: Noise, foot: (i32, i32, i32)) {
        let base = (f64::from(foot.0), f64::from(foot.1 - 1), f64::from(foot.2));
        let size = noise.chance(foot.0, foot.2);
        match self {
            Self::Poplar => poplar(volume, noise, base, 13.0 + 9.0 * size),
            Self::Birch => birch(volume, noise, base, 8.0 + 5.0 * size),
            Self::Oak => broad(volume, noise, base, 6.0 + 4.0 * size, &GREEN),
            Self::GoldenOak => broad(volume, noise, base, 6.0 + 5.0 * size, &COPPER),
            Self::Spruce => spruce(volume, noise, base, 11.0 + 10.0 * size),
            Self::Willow => willow(volume, noise, base, 7.0 + 2.0 * size),
            Self::WindBent => wind_bent(volume, noise, base, 5.0 + 3.0 * size),
        }
    }
}

type Point = (f64, f64, f64);

fn above(base: Point, height: f64) -> Point {
    (base.0, base.1 + height, base.2)
}

fn poplar(volume: &mut Volume, noise: Noise, base: Point, height: f64) {
    limb(volume, base, above(base, height - 2.0), "poplar_log");
    let mut y = 3.0;
    while y < height {
        let t = (y - 3.0) / (height - 3.0);
        let wide = 0.9 + 1.7 * (t * std::f64::consts::PI).sin().powf(0.6) * (1.0 - 0.45 * t);
        blob(volume, noise, above(base, y), (wide, 1.8), &GOLD);
        y += 1.5;
    }
    blob(volume, noise, above(base, height), (0.9, 2.0), &GOLD);
}

fn birch(volume: &mut Volume, noise: Noise, base: Point, height: f64) {
    limb(volume, base, above(base, height - 1.0), "birch_log");
    blob(
        volume,
        noise,
        above(base, height * 0.62),
        (2.7, 2.2),
        &BIRCH,
    );
    blob(volume, noise, above(base, height * 0.9), (2.0, 2.4), &BIRCH);
}

fn broad(volume: &mut Volume, noise: Noise, base: Point, height: f64, kinds: &[&str]) {
    let turn = noise.chance(base.2 as i32, base.0 as i32) * TAU;
    limb(volume, base, above(base, height), "oak_log");
    blob(volume, noise, above(base, height + 0.5), (3.4, 2.6), kinds);
    for arm in 0..4 {
        let angle = turn + f64::from(arm) * TAU / 4.0;
        let start = above(base, height * 0.62);
        let end = (
            base.0 + angle.cos() * 3.0,
            base.1 + height * 0.62 + 1.5 + f64::from(arm % 2),
            base.2 + angle.sin() * 3.0,
        );
        limb(volume, start, end, "oak_log");
        blob(volume, noise, end, (2.7, 1.9), kinds);
    }
}

fn spruce(volume: &mut Volume, noise: Noise, base: Point, height: f64) {
    limb(volume, base, above(base, height), "spruce_log");
    let mut y = 2.5;
    while y <= height + 1.0 {
        let left = 1.0 - (y - 2.5) / (height - 1.0);
        let layer = if (y * 0.5) as i32 % 2 == 0 { 1.0 } else { 0.62 };
        blob(
            volume,
            noise,
            above(base, y),
            (0.8 + 3.6 * left * layer, 1.3),
            &["spruce_leaves"],
        );
        y += 1.0;
    }
}

/// Hangs over the water.
fn willow(volume: &mut Volume, noise: Noise, base: Point, height: f64) {
    limb(volume, base, above(base, height), "mangrove_log");
    let kinds = ["mangrove_leaves"];
    blob(volume, noise, above(base, height + 0.5), (5.0, 2.7), &kinds);
    let (x, z) = (base.0 as i32, base.2 as i32);
    for dx in -5i32..=5 {
        for dz in -5i32..=5 {
            let distance = f64::from(dx).hypot(f64::from(dz));
            if !(3.2..5.2).contains(&distance) || noise.fork(2).chance(x + dx, z + dz) > 0.5 {
                continue;
            }
            let length = noise.fork(3).between(x + dx, z + dz, 3, 6);
            let top = (base.1 + height) as i32;
            for y in top - length..=top {
                volume.set_if_air(x + dx, y, z + dz, &leaves("mangrove_leaves"));
            }
        }
    }
}

/// The wind comes from the sea in the west, so the crown points east.
fn wind_bent(volume: &mut Volume, noise: Noise, base: Point, height: f64) {
    let elbow = (base.0 + 1.5, base.1 + height * 0.55, base.2);
    let head = (base.0 + 5.0, base.1 + height, base.2);
    limb(volume, base, elbow, "dark_oak_log");
    limb(volume, elbow, head, "dark_oak_log");
    let kinds = ["dark_oak_leaves", "oak_leaves"];
    blob(
        volume,
        noise,
        (head.0 + 1.5, head.1 + 0.6, head.2),
        (4.0, 1.5),
        &kinds,
    );
    blob(
        volume,
        noise,
        (head.0 - 1.5, head.1 + 1.0, head.2 + 1.0),
        (2.8, 1.2),
        &kinds,
    );
}
