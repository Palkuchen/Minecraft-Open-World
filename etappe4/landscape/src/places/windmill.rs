use crate::{blocks::lantern, volume::Volume};

const TOWER_HEIGHT: i32 = 15;
const ARM: i32 = 11;
const FOOT_RADIUS: f64 = 4.6;
const TAPER: f64 = 0.1;

/// The sails face west, into the wind and the evening sun.
pub fn build(volume: &mut Volume, x: i32, ground: i32, z: i32) {
    build_tower(volume, x, ground, z);
    build_sails(volume, x - 6, ground + TOWER_HEIGHT - 1, z);
}

fn build_tower(volume: &mut Volume, x: i32, ground: i32, z: i32) {
    for step in -5..=TOWER_HEIGHT + 4 {
        let radius = if step <= TOWER_HEIGHT {
            FOOT_RADIUS - TAPER * f64::from(step.max(0))
        } else {
            3.9 - f64::from(step - TOWER_HEIGHT) * 0.9
        };
        let block = match step {
            ..3 => "stone_bricks",
            3..=TOWER_HEIGHT => "calcite",
            _ => "dark_oak_planks",
        };
        let reach = radius.ceil() as i32;
        for dx in -reach..=reach {
            for dz in -reach..=reach {
                let distance = f64::from(dx).hypot(f64::from(dz));
                if distance > radius {
                    continue;
                }
                let inside = distance < radius - 1.1 && (1..TOWER_HEIGHT).contains(&step);
                volume.set(
                    x + dx,
                    ground + step,
                    z + dz,
                    if inside { "air" } else { block },
                );
            }
        }
    }
    for (dx, dz, y) in [(4, 0, 6), (-4, 0, 6), (0, 4, 9), (0, -4, 9), (3, 0, 12)] {
        volume.set(x + dx, ground + y, z + dz, "glass_pane");
        volume.set(
            x + dx - dx.signum(),
            ground + y,
            z + dz - dz.signum(),
            &lantern(true),
        );
        volume.set(
            x + dx - dx.signum(),
            ground + y + 1,
            z + dz - dz.signum(),
            "spruce_planks",
        );
    }
    volume.fill((x, ground + 1, z - 5), (x, ground + 2, z - 3), "air");
}

fn build_sails(volume: &mut Volume, x: i32, y: i32, z: i32) {
    volume.fill((x, y, z), (x + 3, y, z), "stripped_dark_oak_log[axis=x]");
    for step in 1..=ARM {
        // The cross is turned a little, so the mill looks caught in motion.
        let lean = (step + 1) / 3;
        for (dy, dz, cloth_dy, cloth_dz) in [
            (step, lean, 0, 1),
            (-lean, step, -1, 0),
            (-step, -lean, 0, -1),
            (lean, -step, 1, 0),
        ] {
            volume.set(x, y + dy, z + dz, "spruce_planks");
            if step < 3 {
                continue;
            }
            for width in 1..=2 {
                volume.set(
                    x,
                    y + dy + cloth_dy * width,
                    z + dz + cloth_dz * width,
                    "white_wool",
                );
            }
        }
    }
}
