use crate::{blocks::lantern, terrain::Terrain, town, volume::Volume};

const SPACING: usize = 56;
const FIRST: usize = 30;
const SIDE: f64 = 3.0;

/// Warm light means safe: a lantern every few steps along the paths.
pub fn build(terrain: &Terrain, volume: &mut Volume) {
    for trail in &terrain.trails {
        let samples = &trail.route.samples;
        for index in (FIRST..samples.len() - 2).step_by(SPACING) {
            let (here, next) = (samples[index], samples[index + 2]);
            let length = (next.0 - here.0).hypot(next.1 - here.1);
            let side = if (index / SPACING).is_multiple_of(2) {
                SIDE
            } else {
                -SIDE
            };
            let x = (here.0 - (next.1 - here.1) / length * side).round() as i32;
            let z = (here.1 + (next.0 - here.0) / length * side).round() as i32;
            let ground = terrain.ground(x, z);
            if !terrain.is_land(x, z) || town::contains(x, z) || !volume.is_air(x, ground + 1, z) {
                continue;
            }
            volume.set(x, ground, z, "mossy_cobblestone");
            volume.fill((x, ground + 1, z), (x, ground + 2, z), "spruce_fence");
            volume.set(x, ground + 3, z, &lantern(false));
        }
    }
}
