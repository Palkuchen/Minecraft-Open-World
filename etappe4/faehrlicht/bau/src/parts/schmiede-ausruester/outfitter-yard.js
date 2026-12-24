import { BACK, HALF } from "./outfitter-plan.js";

const STORE_Z = BACK - 3;
const REACH = 4;

/** Behind the house spars and rolled sails wait on trestles. */
export function buildOutfitterYard(frame) {
    frame.fill([-REACH, 1, STORE_Z], [REACH, 1, STORE_Z], "stripped_spruce_log[axis=x]");
    frame.fill([-REACH + 1, 2, STORE_Z], [REACH - 1, 2, STORE_Z], "stripped_birch_log[axis=x]");
    for (const x of [-REACH, 0, REACH]) {
        frame.fill([x, 1, STORE_Z], [x, 2, STORE_Z], "spruce_fence");
    }
    frame.fill([-REACH + 1, 3, STORE_Z], [-1, 3, STORE_Z], "white_wool_slab");
    frame.fill([1, 3, STORE_Z], [REACH - 1, 3, STORE_Z], "cyan_wool_slab");
    frame.set(HALF, 1, BACK - 1, "barrel[facing=up]");
    frame.set(HALF, 2, BACK - 1, "lantern");
    frame.set(HALF, 1, BACK - 2, "hay_block[axis=y]");
    frame.set(-HALF, 1, BACK - 1, "barrel[facing=up]");
    frame.set(-HALF, 2, BACK - 1, "potted_flowering_azalea_bush");
}
