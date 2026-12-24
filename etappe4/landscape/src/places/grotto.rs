use crate::{noise::Noise, terrain::river::WATERFALL, volume::Volume};

const CENTER: (i32, i32) = (60, -66);
const RADIUS: (f64, f64, f64) = (9.0, 5.6, 8.0);
const SHELL: f64 = 1.5;
const POOL_RADIUS: f64 = 3.2;
const DOOR_Z: std::ops::RangeInclusive<i32> = -61..=-60;
const LEDGE_X: std::ops::RangeInclusive<i32> = 44..=46;
const SHORE_Z: i32 = -52;

/// A cave behind the waterfall. From the path you only see it from the side.
pub fn build(noise: Noise, volume: &mut Volume) {
    let noise = noise.fork(51);
    let floor = WATERFALL.below;
    hollow_out(volume, noise, floor);
    open_door(volume, floor);
    decorate(volume, noise, floor);
}

fn distance(x: i32, y: i32, z: i32, floor: i32) -> f64 {
    let dx = f64::from(x - CENTER.0) / RADIUS.0;
    let dy = f64::from(y - floor - 1) / RADIUS.1;
    let dz = f64::from(z - CENTER.1) / RADIUS.2;
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Lines the cave with rock, so that the river above stays where it is.
fn hollow_out(volume: &mut Volume, noise: Noise, floor: i32) {
    for x in CENTER.0 - 11..=CENTER.0 + 11 {
        for z in CENTER.1 - 10..=CENTER.1 + 10 {
            for y in floor - 3..=floor + 8 {
                let rough = distance(x, y, z, floor) + 0.12 * noise.chance(x * 17 + y, z);
                let wall = 1.0 + SHELL / RADIUS.1;
                if rough < 1.0 && y > floor {
                    volume.set(x, y, z, "air");
                } else if rough < wall && x >= WATERFALL.x {
                    let grain = noise.fork(1).chance(x * 13 + y, z);
                    let block = match grain {
                        0.0..0.45 => "stone",
                        0.45..0.7 => "tuff",
                        0.7..0.85 => "calcite",
                        _ => "moss_block",
                    };
                    volume.set(x, y, z, block);
                }
            }
        }
    }
}

/// A ledge along the pool leads from the path behind the falling water.
fn open_door(volume: &mut Volume, floor: i32) {
    let inside = CENTER.0 - 4;
    clear_way(volume, floor, LEDGE_X, *DOOR_Z.start()..=SHORE_Z);
    clear_way(volume, floor, *LEDGE_X.start()..=inside, DOOR_Z);
}

fn clear_way(
    volume: &mut Volume,
    floor: i32,
    xs: std::ops::RangeInclusive<i32>,
    zs: std::ops::RangeInclusive<i32>,
) {
    for z in zs {
        for x in xs.clone() {
            volume.fill((x, floor - 3, z), (x, floor, z), "mossy_cobblestone");
            volume.fill((x, floor + 1, z), (x, floor + 3, z), "air");
        }
    }
}

fn decorate(volume: &mut Volume, noise: Noise, floor: i32) {
    for x in CENTER.0 - 9..=CENTER.0 + 9 {
        for z in CENTER.1 - 8..=CENTER.1 + 8 {
            let luck = noise.fork(2).chance(x, z);
            let from_pool = f64::from(x - CENTER.0 - 2).hypot(f64::from(z - CENTER.1));
            if !volume.is_air(x, floor + 1, z) {
                continue;
            }
            if from_pool < POOL_RADIUS {
                volume.set(x, floor, z, "water[level=0]");
                volume.set(
                    x,
                    floor - 1,
                    z,
                    if luck < 0.3 { "sea_lantern" } else { "clay" },
                );
                continue;
            }
            match luck {
                0.0..0.25 => volume.set(x, floor + 1, z, "moss_carpet"),
                0.25..0.32 => volume.set(x, floor + 1, z, "azalea"),
                0.32..0.4 => volume.set(
                    x,
                    floor + 1,
                    z,
                    "amethyst_cluster[facing=up,waterlogged=false]",
                ),
                0.4..0.45 => volume.set(
                    x,
                    floor + 1,
                    z,
                    "candle[candles=3,lit=true,waterlogged=false]",
                ),
                _ => {}
            }
            hang_vines(volume, noise, x, z, floor);
        }
    }
}

fn hang_vines(volume: &mut Volume, noise: Noise, x: i32, z: i32, floor: i32) {
    if noise.fork(3).chance(x, z) > 0.3 {
        return;
    }
    let Some(ceiling) = (floor + 3..floor + 9).find(|y| !volume.is_air(x, *y, z)) else {
        return;
    };
    let length = noise.fork(4).between(x, z, 1, 3).min(ceiling - floor - 3);
    for drop in 1..=length {
        let state = if drop == length {
            "cave_vines[age=25,berries=true]"
        } else {
            "cave_vines_plant[berries=true]"
        };
        volume.set(x, ceiling - drop, z, state);
    }
}
