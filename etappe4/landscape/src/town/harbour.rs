use super::Terrace;
use crate::{
    blocks::{lantern, log, slab},
    hull::{Axis, Hull},
    noise::Noise,
    terrain::river::SEA_LEVEL,
    volume::Volume,
};

const SEABED: i32 = 44;
const PIER_END: i32 = 222;
const POST_SPACING: i32 = 7;
const PIERS: [(i32, i32); 3] = [(48, 1), (73, 2), (98, 1)];
const STALLS: [(i32, &str); 4] = [
    (40, "orange_wool"),
    (58, "white_wool"),
    (86, "light_blue_wool"),
    (108, "yellow_wool"),
];
const MAST_HEIGHT: i32 = 17;

pub fn build(volume: &mut Volume, noise: Noise, quay: &Terrace) {
    build_quay_wall(volume, quay);
    for (z, half_width) in PIERS {
        build_pier(volume, quay, z, half_width);
    }
    for (z, cloth) in STALLS {
        build_stall(volume, quay, z, cloth);
    }
    for z in (quay.north..=quay.south).step_by(5) {
        if noise.fork(70).chance(z, 0) < 0.5 {
            volume.set(
                quay.east - 2,
                quay.ground + 1,
                z + 1,
                "barrel[facing=up,open=false]",
            );
            volume.set_if_air(quay.east - 2, quay.ground + 1, z + 2, "hay_block[axis=x]");
        }
    }
    build_ferry(volume);
    for (x, z) in [(204, 53), (213, 43), (208, 93), (200, 104)] {
        rowing_boat(volume, x, z);
    }
}

fn build_quay_wall(volume: &mut Volume, quay: &Terrace) {
    for z in quay.north..=quay.south {
        volume.fill(
            (quay.east - 1, SEABED, z),
            (quay.east, quay.ground, z),
            "stone_bricks",
        );
        if z % POST_SPACING == 0 {
            volume.set(quay.east, quay.ground + 1, z, "spruce_fence");
            volume.set(quay.east, quay.ground + 2, z, &lantern(false));
        }
    }
}

fn build_pier(volume: &mut Volume, quay: &Terrace, z: i32, half_width: i32) {
    for x in quay.east + 1..=PIER_END {
        for dz in -half_width..=half_width {
            volume.set(x, quay.ground, z + dz, "spruce_planks");
        }
        if x % POST_SPACING != 0 {
            continue;
        }
        for side in [-half_width - 1, half_width + 1] {
            volume.fill(
                (x, SEABED, z + side),
                (x, quay.ground + 1, z + side),
                &log("spruce_log", "y"),
            );
            volume.set(x, quay.ground + 2, z + side, &lantern(false));
        }
    }
}

fn build_stall(volume: &mut Volume, quay: &Terrace, z: i32, cloth: &str) {
    let (west, east, floor) = (quay.west + 3, quay.west + 6, quay.ground + 1);
    for (x, z) in [(west, z), (east, z), (west, z + 4), (east, z + 4)] {
        volume.fill((x, floor, z), (x, floor + 1, z), "spruce_fence");
    }
    for dz in 0..=4 {
        let block = if dz % 2 == 0 { cloth } else { "white_wool" };
        volume.fill((west, floor + 2, z + dz), (east, floor + 2, z + dz), block);
    }
    volume.set(west + 1, floor, z + 1, "barrel[facing=up,open=false]");
    volume.set(west + 1, floor, z + 2, "composter[level=0]");
    volume.set(west + 1, floor, z + 3, "pumpkin");
    volume.set(west + 1, floor + 1, z + 1, &lantern(false));
}

/// Comes out of the fog and heads for the longest pier.
fn build_ferry(volume: &mut Volume) {
    let (x, z) = (238, 73);
    let hull = Hull {
        center: (x, z),
        base: SEA_LEVEL - 2,
        half_length: 13,
        half_width: 4.6,
        height: 5.0,
        axis: Axis::X,
        planks: "dark_oak_planks",
        slabs: "dark_oak_slab",
        keel: "stripped_oak_log",
    };
    hull.upright(volume);
    let deck = SEA_LEVEL + 1;
    for dx in -11i32..=11 {
        for dz in -4..=4 {
            if volume.kind(x + dx, deck, z + dz) == "air"
                || volume.kind(x + dx, deck, z + dz) == "water"
            {
                let inside = volume.kind(x + dx, deck - 2, z + dz) != "water";
                if inside && dx.abs() + i32::abs(dz) < 13 {
                    volume.set(x + dx, deck, z + dz, &slab("spruce_slab", "top"));
                }
            }
        }
    }
    volume.fill(
        (x, deck, z),
        (x, deck + MAST_HEIGHT, z),
        &log("stripped_spruce_log", "y"),
    );
    for y in 4..MAST_HEIGHT {
        let half = 6 - (y - 9).abs() / 3;
        let belly = i32::from((6..14).contains(&y));
        let cloth = if y % 5 == 0 {
            "orange_wool"
        } else {
            "white_wool"
        };
        volume.fill(
            (x - 1 - belly, deck + y, z - half),
            (x - 1 - belly, deck + y, z + half),
            cloth,
        );
    }
    for dx in [-11, 11] {
        volume.set(x + dx, deck + 1, z, "spruce_fence");
        volume.set(x + dx, deck + 2, z, &lantern(false));
    }
}

fn rowing_boat(volume: &mut Volume, x: i32, z: i32) {
    Hull {
        center: (x, z),
        base: SEA_LEVEL,
        half_length: 4,
        half_width: 1.6,
        height: 1.0,
        axis: Axis::X,
        planks: "oak_planks",
        slabs: "oak_slab",
        keel: "oak_log",
    }
    .upright(volume);
}
