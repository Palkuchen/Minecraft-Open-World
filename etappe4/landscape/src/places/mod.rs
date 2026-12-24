mod gate;
mod grotto;
mod hull_rest;
mod lantern_tree;
mod lanterns;
mod mill;
mod weir;
mod windmill;

use crate::{flora::Clearing, terrain::Terrain, volume::Volume};

const HULL_REST: (i32, i32) = (-191, -64);
const LANTERN_TREE: (i32, i32) = (-71, 126);
const WINDMILL: (i32, i32) = (1, 59);

/// Cuts into rock and water, so it has to run before anything grows.
pub fn build(terrain: &Terrain, volume: &mut Volume) {
    weir::build_all(terrain, volume);
    grotto::build(terrain.noise, volume);
    mill::build(terrain, volume);
    windmill::build(
        volume,
        WINDMILL.0,
        terrain.ground(WINDMILL.0, WINDMILL.1),
        WINDMILL.1,
    );
    gate::build(terrain.noise, volume);
    hull_rest::build(terrain, volume, HULL_REST);
    lantern_tree::build(terrain, volume, LANTERN_TREE);
    lanterns::build(terrain, volume);
}

pub fn clearings() -> Vec<Clearing> {
    let spots = [
        (HULL_REST, 15.0),
        ((HULL_REST.0 - 18, HULL_REST.1), 18.0),
        (LANTERN_TREE, 17.0),
        (WINDMILL, 16.0),
        ((WINDMILL.0 + 22, WINDMILL.1 - 8), 16.0),
        (mill::CENTER, 13.0),
        ((50, -58), 9.0),
        ((42, -52), 9.0),
        ((36, -66), 15.0),
        ((70, -66), 12.0),
        ((122, 84), 22.0),
    ];
    spots
        .into_iter()
        .map(|(center, radius)| Clearing { center, radius })
        .collect()
}
