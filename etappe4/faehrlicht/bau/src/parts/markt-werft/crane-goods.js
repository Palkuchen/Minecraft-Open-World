import { lanternPole } from "./site.js";

const LOAD = 5;

/** The rope runs over both sheaves. A pallet with barrels hangs on the hook above the water. */
export function hangLoad(frame, { from, drop, rope }) {
    frame.fill([from, rope, 0], [drop - 1, rope, 0], "iron_chain[axis=x]");
    frame.set(drop, rope, 0, "dark_oak_stairs[facing=west]");
    frame.fill([drop, LOAD + 4, 0], [drop, rope - 1, 0], "iron_chain[axis=y]");
    frame.fill([drop - 1, LOAD + 3, 0], [drop + 1, LOAD + 3, 0], "stripped_dark_oak_log[axis=x]");
    frame.fill([drop - 1, LOAD, -1], [drop + 1, LOAD, 1], "spruce_slab[type=top]");
    for (const x of [drop - 1, drop + 1]) {
        frame.fill([x, LOAD + 1, 0], [x, LOAD + 2, 0], "iron_chain[axis=y]");
        frame.set(x, LOAD + 1, 1, "barrel[facing=up]");
    }
    frame.set(drop, LOAD + 1, 0, "barrel[facing=east]");
    frame.set(drop, LOAD + 2, 0, "barrel[facing=up]");
    frame.set(drop, LOAD + 1, -1, "hay_block[axis=x]");
    frame.set(drop - 1, LOAD + 1, -1, "stripped_oak_wood");
}

/** Goods wait on the side away from the crane master, the way along the quay stays free. */
export function stackCrates(frame) {
    frame.fill([0, 1, 4], [1, 1, 5], "barrel[facing=up]");
    frame.set(1, 1, 4, "barrel[facing=south]");
    frame.set(0, 2, 4, "barrel[facing=west]");
    frame.set(1, 2, 4, "stripped_oak_wood");
    frame.set(1, 3, 4, "orange_wool_slab");
    frame.set(2, 1, 4, "composter[level=0]");
    frame.set(-1, 1, 4, "hay_block[axis=y]");
    frame.fill([-1, 1, -4], [1, 1, -4], "spruce_log[axis=x]");
    frame.fill([0, 2, -4], [1, 2, -4], "spruce_log[axis=x]");
    frame.set(2, 1, -4, "barrel[facing=up]");
    lanternPole(frame, [-4, 0, -4], [0, 1]);
    frame.set(2, 2, -4, "lantern");
}
