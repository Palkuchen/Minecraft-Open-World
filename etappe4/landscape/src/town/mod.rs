mod harbour;
mod house;
mod lighthouse;

use crate::{
    blocks::{lantern, stairs},
    noise::{Noise, lerp, ramp},
    volume::Volume,
};
pub use house::House;

const BLEND: f64 = 16.0;
const STAIR_Z: std::ops::RangeInclusive<i32> = 71..=75;
const LANE: i32 = 4;
const LIGHTHOUSE: (i32, i32) = (116, 88);
const LIGHTHOUSE_GROUND: i32 = 91;
const LIGHTHOUSE_YARD: f64 = 8.0;
const LAMP_SPACING: i32 = 11;

/// One level of the slope, from its western to its eastern edge.
struct Terrace {
    west: i32,
    east: i32,
    north: i32,
    south: i32,
    ground: i32,
}

const TERRACES: [Terrace; 5] = [
    Terrace {
        west: 178,
        east: 190,
        north: 28,
        south: 118,
        ground: 64,
    },
    Terrace {
        west: 166,
        east: 177,
        north: 32,
        south: 114,
        ground: 69,
    },
    Terrace {
        west: 154,
        east: 165,
        north: 38,
        south: 108,
        ground: 74,
    },
    Terrace {
        west: 142,
        east: 153,
        north: 44,
        south: 102,
        ground: 79,
    },
    Terrace {
        west: 130,
        east: 141,
        north: 52,
        south: 94,
        ground: 84,
    },
];

impl Terrace {
    fn distance(&self, x: i32, z: i32) -> f64 {
        let dx = (self.west - x).max(x - self.east).max(0);
        let dz = (self.north - z).max(z - self.south).max(0);
        f64::from(dx).hypot(f64::from(dz))
    }
}

fn closest(x: i32, z: i32) -> (&'static Terrace, f64) {
    let distances = TERRACES
        .iter()
        .map(|terrace| (terrace, terrace.distance(x, z)));
    distances
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("the town has terraces")
}

fn from_lighthouse(x: i32, z: i32) -> f64 {
    f64::from(x - LIGHTHOUSE.0).hypot(f64::from(z - LIGHTHOUSE.1))
}

/// Presses the terraces into the slope.
pub fn level(x: i32, z: i32, natural: f64) -> f64 {
    let (terrace, distance) = closest(x, z);
    if distance == 0.0 {
        return f64::from(terrace.ground);
    }
    let yard = ramp(
        from_lighthouse(x, z),
        LIGHTHOUSE_YARD,
        LIGHTHOUSE_YARD + BLEND,
    );
    let height = lerp(f64::from(LIGHTHOUSE_GROUND), natural, yard);
    if x > TERRACES[0].east {
        return height;
    }
    lerp(
        f64::from(terrace.ground),
        height,
        ramp(distance, 0.0, BLEND),
    )
}

pub fn contains(x: i32, z: i32) -> bool {
    closest(x, z).1 == 0.0 || from_lighthouse(x, z) < LIGHTHOUSE_YARD
}

pub fn build(volume: &mut Volume, noise: Noise) {
    for terrace in &TERRACES {
        pave(volume, noise, terrace);
    }
    for pair in TERRACES.windows(2) {
        build_wall(volume, noise, &pair[1], pair[0].ground);
        build_steps(volume, &pair[1], pair[0].ground);
        build_houses(volume, noise, &pair[1]);
    }
    harbour::build(volume, noise, &TERRACES[0]);
    lighthouse::build(volume, LIGHTHOUSE.0, LIGHTHOUSE_GROUND, LIGHTHOUSE.1);
}

fn masonry(noise: Noise, x: i32, y: i32, z: i32) -> &'static str {
    match noise.fork(60).chance(x * 57 + y, z) {
        0.0..0.55 => "stone_bricks",
        0.55..0.75 => "cobblestone",
        0.75..0.92 => "mossy_stone_bricks",
        _ => "mossy_cobblestone",
    }
}

/// Lanes are paved, the ground between the houses stays green.
fn pave(volume: &mut Volume, noise: Noise, terrace: &Terrace) {
    let whole = terrace.ground == TERRACES[0].ground;
    for z in terrace.north..=terrace.south {
        for x in terrace.west..=terrace.east {
            if !whole && x <= terrace.east - LANE && !STAIR_Z.contains(&z) {
                continue;
            }
            let block = match noise.fork(61).chance(x, z) {
                0.0..0.45 => "stone_bricks",
                0.45..0.7 => "cobblestone",
                0.7..0.85 => "andesite",
                0.85..0.95 => "gravel",
                _ => "mossy_cobblestone",
            };
            volume.set(x, terrace.ground, z, block);
        }
    }
}

fn build_wall(volume: &mut Volume, noise: Noise, terrace: &Terrace, below: i32) {
    let x = terrace.east;
    for z in terrace.north..=terrace.south {
        for y in below - 1..=terrace.ground {
            volume.set(x, y, z, masonry(noise, x, y, z));
        }
        if STAIR_Z.contains(&z) {
            continue;
        }
        volume.set(x, terrace.ground + 1, z, "spruce_fence");
        if (z - terrace.north) % LAMP_SPACING == LAMP_SPACING / 2 {
            volume.set(x, terrace.ground + 2, z, &lantern(false));
        } else if noise.fork(62).chance(x, z) < 0.35 {
            volume.set(x + 1, terrace.ground - 1, z, "moss_block");
            volume.set(x + 1, terrace.ground, z, "flowering_azalea");
        }
    }
}

fn build_steps(volume: &mut Volume, terrace: &Terrace, below: i32) {
    let count = terrace.ground - below;
    for step in 0..count {
        let (x, y) = (terrace.east - step, below + 1 + step);
        for z in STAIR_Z {
            volume.fill((x, below - 1, z), (x, y - 1, z), "stone_bricks");
            volume.set(x, y, z, &stairs("stone_brick_stairs", "west"));
            volume.fill((x, y + 1, z), (x, terrace.ground + 2, z), "air");
        }
    }
}

fn build_houses(volume: &mut Volume, noise: Noise, terrace: &Terrace) {
    let noise = noise.fork(63);
    let mut north = terrace.north + 1;
    while north + 7 <= terrace.south {
        let width = noise.between(terrace.west, north, 3, 4) * 2 + 1;
        let south = north + width - 1;
        let hits_stairs = south + 2 >= *STAIR_Z.start() && north - 2 <= *STAIR_Z.end();
        if hits_stairs {
            north = STAIR_Z.end() + 3;
            continue;
        }
        if south > terrace.south {
            break;
        }
        House {
            west: terrace.east - LANE - 7,
            east: terrace.east - LANE - 1,
            north,
            south,
            ground: terrace.ground,
            style: noise.between(north, terrace.west, 0, 99) as usize,
        }
        .build(volume);
        north = south + noise.between(south, terrace.west, 4, 6);
    }
}
