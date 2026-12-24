use super::river::{Reach, SEA_LEVEL};
use crate::{
    noise::{Noise, bump, lerp, ramp},
    volume::HALF,
};

const SEABED: f64 = 48.0;
const HARBOUR: (f64, f64) = (222.0, 72.0);
const HARBOUR_RADIUS: f64 = 44.0;
const UPPER_VALLEY: f64 = 20.0;
const LOWER_VALLEY: f64 = 52.0;
const RIVER_DEPTH: f64 = 3.0;

/// Height of the bare land, before river, paths and town.
pub fn land(noise: Noise, x: f64, z: f64) -> f64 {
    let ridges = 1.0 - noise.fork(1).layered(x, z, 60.0, 4).abs() * 1.6;
    let mountain = bump(x, z, (118.0, -150.0), (72.0, 62.0)) * (52.0 + 26.0 * ridges);
    let north = bump(x, z, (-60.0, -178.0), (130.0, 48.0)) * (18.0 + 18.0 * ridges);
    let south = bump(x, z, (-50.0, 140.0), (110.0, 56.0)) * 22.0;
    let headland = bump(x, z, (-190.0, -72.0), (34.0, 40.0)) * 16.0;
    let town = bump(x, z, (112.0, 78.0), (52.0, 62.0)) * 24.0;
    let rolling = 11.0 * noise.fork(2).layered(x, z, 90.0, 4);
    let height = 71.0 + rolling + mountain + north + south + headland + town;
    lerp(SEABED, height, inland(noise, x, z))
}

/// 0 in the open sea, 1 inland. The west coast falls off steeply, the other shores gently.
fn inland(noise: Noise, x: f64, z: f64) -> f64 {
    let edge = f64::from(HALF) - 26.0;
    let reach = ((x / edge).abs().powi(3) + (z / edge).abs().powi(3)).cbrt();
    let wobble = 0.17 * noise.fork(3).layered(x, z, 110.0, 5) + 0.05;
    let west = ramp(-x, 120.0, 200.0);
    let shore = ramp(1.0 - reach + wobble, 0.0, lerp(0.24, 0.10, west));
    let harbour = (x - HARBOUR.0).hypot((z - HARBOUR.1) * 0.8);
    shore * ramp(harbour, HARBOUR_RADIUS - 8.0, HARBOUR_RADIUS + 14.0)
}

/// Cuts the river and its valley into the land.
pub fn carve(land: f64, reach: Reach, noise: Noise, x: f64, z: f64) -> f64 {
    let level = f64::from(reach.level);
    if reach.shore <= 0.0 {
        let depth = (1.0 - reach.shore * 0.7).min(RIVER_DEPTH + 1.0);
        return (level - depth).min(if reach.level == SEA_LEVEL {
            land.max(SEABED)
        } else {
            level
        });
    }
    let sheltered = ramp(reach.shore, 0.0, 5.0);
    let meadow =
        reach.valley_level + 1.2 + 1.2 * noise.fork(4).smooth(x, z, 26.0) + reach.shore * 0.05;
    let floor = lerp(level + 1.0, meadow, sheltered);
    let valley = lerp(UPPER_VALLEY, LOWER_VALLEY, ramp(reach.progress, 0.2, 0.6));
    let open_sea = ramp(-x, 172.0, 194.0);
    let rise = ramp(reach.shore, 4.0, 4.0 + valley);
    lerp(lerp(floor, land, rise), land, open_sea)
}
