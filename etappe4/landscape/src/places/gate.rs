use std::f64::consts::PI;

use crate::{blocks::lantern, noise::Noise, terrain::river::SEA_LEVEL, volume::Volume};

const CENTER: (i32, i32) = (-212, 11);
const RADIUS: f64 = 17.0;
const FOOT: i32 = 14;
const STEPS: i32 = 220;
/// Part of the arch that has fallen down, as a share of the half circle.
const GAP: std::ops::Range<f64> = 0.60..0.69;

/// The horizon gate: a broken stone arch over the river mouth, right in front of the sun.
pub fn build(noise: Noise, volume: &mut Volume) {
    let noise = noise.fork(52);
    for step in 0..=STEPS {
        let part = f64::from(step) / f64::from(STEPS);
        if GAP.contains(&part) {
            continue;
        }
        let angle = part * PI;
        let thickness = 1.3 + 1.2 * (angle.cos()).abs();
        let y = f64::from(SEA_LEVEL + 3) + angle.sin() * RADIUS;
        let z = f64::from(CENTER.1) - angle.cos() * RADIUS;
        lump(
            volume,
            noise,
            (CENTER.0, y.round() as i32, z.round() as i32),
            thickness,
        );
    }
    for side in [-1, 1] {
        let z = CENTER.1 + side * RADIUS as i32;
        for y in SEA_LEVEL - FOOT..=SEA_LEVEL + 4 {
            lump(volume, noise, (CENTER.0, y, z), 2.7);
        }
        volume.set(CENTER.0 + 3, SEA_LEVEL + 2, z, "stone_bricks");
        volume.set(CENTER.0 + 3, SEA_LEVEL + 3, z, &lantern(false));
    }
    let top = SEA_LEVEL + RADIUS as i32;
    for (dz, drop) in [(-4, 5), (0, 8), (3, 4)] {
        for y in top - drop..=top {
            volume.set_if_air(CENTER.0, y, CENTER.1 + dz, &crate::blocks::chain());
        }
        volume.set(CENTER.0, top - drop - 1, CENTER.1 + dz, &lantern(true));
    }
}

fn lump(volume: &mut Volume, noise: Noise, (x, y, z): (i32, i32, i32), radius: f64) {
    let reach = radius.ceil() as i32;
    for dx in -reach..=reach {
        for dy in -reach..=reach {
            for dz in -reach..=reach {
                if f64::from(dx * dx + dy * dy + dz * dz).sqrt() > radius {
                    continue;
                }
                let block = match noise.chance((x + dx) * 41 + y + dy, z + dz) {
                    0.0..0.5 => "calcite",
                    0.5..0.75 => "polished_diorite",
                    0.75..0.9 => "stone_bricks",
                    _ => "mossy_stone_bricks",
                };
                volume.set(x + dx, y + dy, z + dz, block);
            }
        }
    }
}
