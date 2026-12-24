pub mod river;
pub mod route;
mod shape;
pub mod surface;
pub mod trail;

use river::{Reach, River, SEA_LEVEL};
use trail::Trail;

use crate::{
    noise::{Noise, lerp, ramp},
    town,
    volume::{HALF, SIZE, columns},
};

const TRAIL_SHOULDER: f64 = 7.0;
const TRAIL_HALF_WIDTH: f64 = 1.6;
const PUDDLE_SCALE: f64 = 17.0;
const PUDDLE_AMOUNT: f64 = 0.24;
const PUDDLE_SHORE: std::ops::Range<f64> = 7.0..46.0;

/// One column of the landscape.
#[derive(Clone, Copy)]
pub struct Column {
    /// Highest solid block.
    pub ground: i32,
    /// Highest water block, if there is water.
    pub water: Option<i32>,
    pub reach: Reach,
    /// Blocks to the middle of the closest path.
    pub trail: f64,
}

pub struct Terrain {
    pub noise: Noise,
    pub trails: Vec<Trail>,
    columns: Vec<Column>,
}

impl Terrain {
    pub fn new(seed: u64) -> Self {
        let noise = Noise::new(seed);
        let river = River::new();
        let bare = |x: f64, z: f64| {
            let reach = river.reach(x.round() as i32, z.round() as i32);
            shape::carve(shape::land(noise, x, z), reach, noise, x, z)
        };
        let trails = Trail::all(bare, |x, z| {
            let reach = river.reach(x.round() as i32, z.round() as i32);
            (reach.shore <= 0.0).then_some(reach.level)
        });
        let mut columns_of_piece = Vec::with_capacity(SIZE * SIZE);
        columns(|x, z| {
            let reach = river.reach(x, z);
            let height = bare(f64::from(x), f64::from(z));
            let (trail, profile) = closest(&trails, x, z);
            let on_trail = 1.0 - ramp(trail, TRAIL_HALF_WIDTH, TRAIL_SHOULDER);
            let in_water = reach.shore <= 0.0;
            let height = if in_water {
                height
            } else {
                lerp(height, profile, on_trail)
            };
            let ground = town::level(x, z, height).round() as i32;
            let level = if in_water { reach.level } else { SEA_LEVEL };
            let water = (ground < level).then_some(level);
            columns_of_piece.push(Column {
                ground,
                water,
                reach,
                trail,
            });
        });
        let mut terrain = Self {
            noise,
            trails,
            columns: columns_of_piece,
        };
        terrain.add_puddles();
        terrain
    }

    /// Outside the piece the closest column counts.
    pub fn at(&self, x: i32, z: i32) -> Column {
        self.columns[position(x, z)]
    }

    pub fn ground(&self, x: i32, z: i32) -> i32 {
        self.at(x, z).ground
    }

    pub fn is_land(&self, x: i32, z: i32) -> bool {
        self.at(x, z).water.is_none()
    }

    /// Height difference to the lowest and highest neighbour two blocks away.
    pub fn steepness(&self, x: i32, z: i32) -> i32 {
        let around = [(2, 0), (-2, 0), (0, 2), (0, -2)].map(|(dx, dz)| self.ground(x + dx, z + dz));
        let ground = self.ground(x, z);
        around
            .iter()
            .map(|other| (other - ground).abs())
            .max()
            .unwrap_or(0)
    }

    pub fn on_trail(&self, x: i32, z: i32) -> bool {
        self.at(x, z).trail <= TRAIL_HALF_WIDTH
    }

    /// Wet meadows: shallow water where the floor is level, so nothing can run off.
    fn add_puddles(&mut self) {
        let mut puddles = Vec::new();
        columns(|x, z| {
            let column = self.at(x, z);
            let amount = self
                .noise
                .fork(5)
                .smooth(f64::from(x), f64::from(z), PUDDLE_SCALE);
            let wet = PUDDLE_SHORE.contains(&column.reach.shore)
                && x > -170
                && x < -26
                && column.trail > 5.0
                && column.water.is_none()
                && amount > PUDDLE_AMOUNT;
            let level =
                (-1..=1).all(|dx| (-1..=1).all(|dz| self.ground(x + dx, z + dz) >= column.ground));
            if wet && level {
                puddles.push((x, z));
            }
        });
        for (x, z) in puddles {
            let column = &mut self.columns[position(x, z)];
            column.water = Some(column.ground);
            column.ground -= 1;
        }
    }
}

fn closest(trails: &[Trail], x: i32, z: i32) -> (f64, f64) {
    let mut best = (f64::INFINITY, 0.0);
    for trail in trails {
        let (index, distance) = trail.route.nearest(f64::from(x), f64::from(z));
        if distance < best.0 {
            best = (distance, trail.profile[index]);
        }
    }
    best
}

fn position(x: i32, z: i32) -> usize {
    let clamped = |value: i32| (value.clamp(-HALF, HALF - 1) + HALF) as usize;
    clamped(z) * SIZE + clamped(x)
}
