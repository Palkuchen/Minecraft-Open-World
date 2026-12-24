use crate::{
    blocks::leaves,
    noise::{Noise, ramp},
    terrain::{Terrain, river::SEA_LEVEL},
    volume::{Volume, columns},
};

const MEADOW_SCALE: f64 = 24.0;
const FLOWER_SCALE: f64 = 13.0;
const FACINGS: [&str; 4] = ["north", "east", "south", "west"];
/// Each patch of flowers sticks to one mix.
const PATCHES: [&[&str]; 5] = [
    &["cornflower", "oxeye_daisy", "azure_bluet"],
    &["poppy", "oxeye_daisy", "wildflowers"],
    &["allium", "pink_tulip", "azure_bluet"],
    &["orange_tulip", "dandelion", "wildflowers"],
    &["lily_of_the_valley", "white_tulip", "cornflower"],
];

pub fn grow(terrain: &Terrain, volume: &mut Volume) {
    let noise = terrain.noise.fork(40);
    columns(|x, z| {
        let column = terrain.at(x, z);
        let y = column.ground + 1;
        if let Some(level) = column.water {
            if level > SEA_LEVEL || column.reach.shore < 1.0 {
                water_plant(volume, noise, (x, level + 1, z), column.reach.shore);
            }
            return;
        }
        if !volume.is_air(x, y, z) {
            return;
        }
        match volume.kind(x, column.ground, z) {
            "grass_block" => meadow(volume, noise, (x, y, z), column.reach.shore),
            "sand" => beach(volume, noise, (x, y, z)),
            _ => {}
        }
    });
}

fn meadow(volume: &mut Volume, noise: Noise, (x, y, z): (i32, i32, i32), shore: f64) {
    let (px, pz) = (f64::from(x), f64::from(z));
    let luck = noise.chance(x, z);
    let lush = ramp(noise.fork(1).layered(px, pz, MEADOW_SCALE, 2), -0.5, 0.6);
    let flowers = noise.fork(2).smooth(px, pz, FLOWER_SCALE);
    if shore < 3.0 && touches_water(volume, x, y - 1, z) && luck < 0.35 {
        for lift in 0..noise.fork(3).between(x, z, 1, 3) {
            volume.set(x, y + lift, z, "sugar_cane[age=0]");
        }
        return;
    }
    if shore < 14.0 && luck < 0.02 {
        return volume.set(x, y, z, "firefly_bush");
    }
    if has_crown(volume, x, y, z) && luck < 0.45 {
        let facing = FACINGS[noise.fork(4).between(x, z, 0, 3) as usize];
        let amount = noise.fork(5).between(x, z, 1, 4);
        let litter = format!("leaf_litter[facing={facing},segment_amount={amount}]");
        return volume.set(x, y, z, if luck < 0.06 { "fern" } else { &litter });
    }
    if flowers > 0.28 && luck < 0.34 {
        let patch = noise.fork(6).smooth(px, pz, 50.0) * 0.5 + 0.5;
        let mix = PATCHES[(patch * PATCHES.len() as f64).clamp(0.0, 4.0) as usize];
        return flower(
            volume,
            noise,
            (x, y, z),
            mix[noise.fork(7).between(x, z, 0, 2) as usize],
        );
    }
    match (luck - 0.05) / (0.2 + 0.75 * lush) {
        ..0.0 if luck < 0.004 => volume.set(x, y, z, &leaves("azalea_leaves")),
        ..0.0 if luck < 0.014 => volume.set(x, y, z, "bush"),
        0.0..0.05 if lush > 0.6 => {
            volume.set(x, y, z, "tall_grass[half=lower]");
            volume.set(x, y + 1, z, "tall_grass[half=upper]");
        }
        0.0..0.52 => volume.set(x, y, z, "short_grass"),
        _ => {}
    }
}

fn flower(volume: &mut Volume, noise: Noise, (x, y, z): (i32, i32, i32), kind: &str) {
    if kind != "wildflowers" {
        return volume.set(x, y, z, kind);
    }
    let facing = FACINGS[noise.fork(8).between(x, z, 0, 3) as usize];
    let amount = noise.fork(9).between(x, z, 2, 4);
    volume.set(
        x,
        y,
        z,
        &format!("wildflowers[facing={facing},flower_amount={amount}]"),
    );
}

fn water_plant(volume: &mut Volume, noise: Noise, (x, y, z): (i32, i32, i32), shore: f64) {
    let calm = noise.fork(10).smooth(f64::from(x), f64::from(z), 9.0);
    let near_shore = shore > -5.0;
    if volume.is_air(x, y, z) && near_shore && calm > 0.2 && noise.chance(x, z) < 0.3 {
        volume.set(x, y, z, "lily_pad");
    }
}

fn beach(volume: &mut Volume, noise: Noise, (x, y, z): (i32, i32, i32)) {
    match noise.chance(x, z) {
        0.0..0.03 => volume.set(x, y, z, "short_dry_grass"),
        0.03..0.045 => volume.set(x, y, z, "tall_dry_grass"),
        _ => {}
    }
}

fn touches_water(volume: &Volume, x: i32, y: i32, z: i32) -> bool {
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .any(|(dx, dz)| volume.kind(x + dx, y, z + dz) == "water")
}

fn has_crown(volume: &Volume, x: i32, y: i32, z: i32) -> bool {
    const CROWN: std::ops::Range<i32> = 3..16;
    CROWN
        .into_iter()
        .any(|lift| volume.kind(x, y + lift, z).ends_with("leaves"))
}
