const DROP = "lantern[hanging=true]";

/** The quay: a ship's spar with a yard arm over the road. */
function quayMast(frame) {
    frame.set(0, 1, 0, "stripped_spruce_wood[axis=y]");
    frame.fill([0, 2, 0], [0, 7, 0], "spruce_fence");
    frame.fill([0, 6, -1], [0, 6, 1], "spruce_fence");
    frame.set(0, 5, 1, DROP);
    frame.set(0, 5, -1, "iron_chain[axis=y]");
}

/** The lower town: a lantern in a little cage of shutters. */
function cageMast(frame) {
    frame.set(0, 1, 0, "stone_brick_wall");
    frame.fill([0, 2, 0], [0, 4, 0], "oak_fence");
    frame.set(0, 5, 0, "lantern");
    for (const [x, z, facing] of [[1, 0, "east"], [-1, 0, "west"], [0, 1, "south"], [0, -1, "north"]]) {
        frame.set(x, 5, z, `oak_trapdoor[facing=${facing},half=bottom,open=true]`);
    }
    frame.set(0, 6, 0, "spruce_slab");
}

/** The middle town: stone below, a cross beam with two lights above. */
function beamMast(frame) {
    frame.set(0, 1, 0, "polished_tuff");
    frame.fill([0, 2, 0], [0, 3, 0], "tuff_brick_wall");
    frame.fill([0, 4, 0], [0, 5, 0], "dark_oak_fence");
    frame.set(0, 6, 0, "dark_oak_fence");
    for (const side of [-1, 1]) {
        frame.set(side, 6, 0, "dark_oak_fence");
        frame.set(side, 5, 0, DROP);
    }
    frame.set(0, 7, 0, "dark_oak_slab");
}

/** The upper town: a copper hood like the one on the lighthouse. */
function hoodMast(frame) {
    frame.set(0, 1, 0, "polished_tuff_wall");
    frame.fill([0, 2, 0], [0, 4, 0], "dark_oak_fence");
    frame.set(0, 5, 0, "lantern");
    for (const [x, facing] of [[1, "east"], [-1, "west"]]) {
        frame.set(x, 5, 0, `waxed_oxidized_copper_trapdoor[facing=${facing},half=bottom,open=true]`);
    }
    frame.set(0, 6, 0, "waxed_oxidized_cut_copper_slab");
}

export const MASTS = [quayMast, cageMast, beamMast, hoodMast];

/** Where no mast has room or the view must stay free. */
export function bollard(frame) {
    frame.set(0, 1, 0, "polished_tuff_wall");
    frame.set(0, 2, 0, "lantern");
}

/** The country road: a crooked branch on a heap of stones. */
export function roadMast(frame, light) {
    frame.set(0, 1, 0, "mossy_cobblestone");
    frame.set(1, 1, 0, "cobblestone_slab");
    frame.set(-1, 1, 0, "tuff_stairs[facing=east]");
    frame.fill([0, 2, 0], [0, 4, 0], "spruce_fence");
    frame.set(0, 5, 0, "spruce_wood[axis=z]");
    frame.set(0, 5, 1, "spruce_fence");
    frame.set(0, 4, 1, `${light}[hanging=true]`);
}
