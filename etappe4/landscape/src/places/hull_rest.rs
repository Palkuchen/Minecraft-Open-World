use crate::{
    blocks::{lantern, log, stairs},
    hull::{Axis, Hull},
    terrain::Terrain,
    volume::Volume,
};

const POST_HEIGHT: i32 = 4;

/// A stranded boat, turned over and propped up on the cliff. Fire, benches and a view of the sun.
pub fn build(terrain: &Terrain, volume: &mut Volume, (x, z): (i32, i32)) {
    let ground = terrain.ground(x, z);
    level_ground(terrain, volume, (x, ground, z));
    Hull {
        center: (x + 3, z),
        base: ground + POST_HEIGHT,
        half_length: 8,
        half_width: 3.6,
        height: 3.4,
        axis: Axis::Z,
        planks: "spruce_planks",
        slabs: "spruce_slab",
        keel: "dark_oak_log",
    }
    .upside_down(volume);
    for dz in [-5, 5] {
        for dx in [0, 6] {
            volume.fill(
                (x + dx, ground + 1, z + dz),
                (x + dx, ground + POST_HEIGHT, z + dz),
                &log("stripped_oak_log", "y"),
            );
        }
        volume.set(x + 3, ground + POST_HEIGHT + 1, z + dz, &lantern(true));
        volume.set(x + 3, ground + POST_HEIGHT + 2, z + dz, "spruce_planks");
    }
    for dz in -4..=4 {
        if dz % 4 != 0 {
            volume.set(x + 5, ground + 1, z + dz, &stairs("spruce_stairs", "east"));
        }
    }
    volume.set(x + 5, ground + 1, z, "barrel[facing=up,open=false]");
    volume.set(x + 5, ground + 1, z - 4, "composter[level=0]");
    volume.set(
        x - 2,
        ground + 1,
        z,
        "campfire[facing=west,lit=true,signal_fire=false,waterlogged=false]",
    );
    for (dx, dz) in [(-2, -3), (-2, 3)] {
        volume.set(x + dx, ground + 1, z + dz, &log("stripped_oak_log", "x"));
        volume.set(
            x + dx + 1,
            ground + 1,
            z + dz,
            &log("stripped_oak_log", "x"),
        );
    }
}

fn level_ground(terrain: &Terrain, volume: &mut Volume, (x, ground, z): (i32, i32, i32)) {
    const RADIUS: i32 = 10;
    for dx in -5..=9 {
        for dz in -RADIUS..=RADIUS {
            if f64::from(dx - 2).hypot(f64::from(dz)) > f64::from(RADIUS) {
                continue;
            }
            let natural = terrain.ground(x + dx, z + dz);
            volume.fill(
                (x + dx, natural.min(ground - 3), z + dz),
                (x + dx, ground - 1, z + dz),
                "dirt",
            );
            volume.set(x + dx, ground, z + dz, "grass_block[snowy=false]");
            volume.fill(
                (x + dx, ground + 1, z + dz),
                (x + dx, natural.max(ground) + 1, z + dz),
                "air",
            );
        }
    }
}
