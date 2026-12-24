use crate::{
    blocks::{lantern, slab},
    volume::Volume,
};

const TOWER_HEIGHT: i32 = 28;
const LAMP_HEIGHT: i32 = 5;
const FOOT_RADIUS: f64 = 5.4;
const TOP_RADIUS: f64 = 3.6;
const BAND: i32 = 7;
const WINDOW_SPACING: i32 = 6;

/// The middle of the town, visible from most of the land.
pub fn build(volume: &mut Volume, x: i32, ground: i32, z: i32) {
    disc(volume, (x, ground, z), 8.0, "stone_bricks");
    for step in 0..=TOWER_HEIGHT {
        let radius = radius_at(step);
        let block = match step {
            0..3 => "stone_bricks",
            _ if step / BAND % 2 == 1 => "orange_terracotta",
            _ => "white_concrete",
        };
        ring(volume, (x, ground + step, z), radius, block);
        if step % WINDOW_SPACING == 4 {
            let reach = radius.round() as i32;
            for (dx, dz) in [(reach, 0), (-reach, 0), (0, reach), (0, -reach)] {
                volume.set(x + dx, ground + step, z + dz, "glass_pane");
                volume.set(
                    x + dx - dx.signum(),
                    ground + step,
                    z + dz - dz.signum(),
                    &lantern(false),
                );
                volume.set(
                    x + dx - dx.signum(),
                    ground + step - 1,
                    z + dz - dz.signum(),
                    "spruce_planks",
                );
            }
        }
    }
    volume.fill((x + 4, ground + 1, z), (x + 6, ground + 2, z), "air");
    build_lamp(volume, x, ground + TOWER_HEIGHT, z);
}

fn radius_at(step: i32) -> f64 {
    FOOT_RADIUS + (TOP_RADIUS - FOOT_RADIUS) * f64::from(step) / f64::from(TOWER_HEIGHT)
}

fn build_lamp(volume: &mut Volume, x: i32, floor: i32, z: i32) {
    disc(volume, (x, floor, z), 5.5, "dark_oak_planks");
    ring(volume, (x, floor + 1, z), 5.5, "dark_oak_fence");
    for y in 1..=LAMP_HEIGHT {
        ring(volume, (x, floor + y, z), 3.0, "glass");
        for (dx, dz) in [(2, 2), (2, -2), (-2, 2), (-2, -2)] {
            volume.set(x + dx, floor + y, z + dz, "waxed_cut_copper");
        }
    }
    volume.fill(
        (x - 1, floor + 2, z - 1),
        (x + 1, floor + 4, z + 1),
        "shroomlight",
    );
    let roof = floor + LAMP_HEIGHT + 1;
    for (step, radius) in [4.4, 3.6, 2.6, 1.6].into_iter().enumerate() {
        disc(
            volume,
            (x, roof + step as i32, z),
            radius,
            "waxed_exposed_cut_copper",
        );
    }
    disc(volume, (x, roof + 4, z), 0.5, "waxed_exposed_copper");
    volume.set(
        x,
        roof + 5,
        z,
        "lightning_rod[facing=up,powered=false,waterlogged=false]",
    );
    disc(
        volume,
        (x, floor - 1, z),
        4.4,
        &slab("dark_oak_slab", "top"),
    );
}

fn disc(volume: &mut Volume, center: (i32, i32, i32), radius: f64, block: &str) {
    around(center, radius, |x, z, _| volume.set(x, center.1, z, block));
}

fn ring(volume: &mut Volume, center: (i32, i32, i32), radius: f64, block: &str) {
    around(center, radius, |x, z, distance| {
        volume.set(
            x,
            center.1,
            z,
            if distance > radius - 1.0 {
                block
            } else {
                "air"
            },
        );
    });
}

fn around(center: (i32, i32, i32), radius: f64, mut visit: impl FnMut(i32, i32, f64)) {
    let reach = radius.ceil() as i32;
    for dx in -reach..=reach {
        for dz in -reach..=reach {
            let distance = f64::from(dx).hypot(f64::from(dz));
            if distance <= radius {
                visit(center.0 + dx, center.2 + dz, distance);
            }
        }
    }
}
