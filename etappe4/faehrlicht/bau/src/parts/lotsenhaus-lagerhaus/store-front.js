import { fullBlock } from "../../kit/styles.js";
import { put } from "../gasthaus-garkueche/pieces.js";
import { STORE } from "./store-plan.js";

const { upper, eaves } = STORE;
const AWNING = { half: 5, y: upper };
const SCALES = 3;

/** A wide door under an awning and a pair of scales as the mark of the house. */
export function buildStoreFront(frame, style) {
    buildDoor(frame, style);
    buildAwning(frame, style);
    hangScales(frame.facing("south", [0, eaves - 1, 1]));
    put(frame, [
        [-7, 1, 1, "barrel[facing=up]"],
        [-6, 1, 1, "barrel[facing=south]"],
        [-7, 2, 1, "potted_fern"],
        [-8, 1, 1, "barrel[facing=up]"],
        [6, 1, 1, "brown_wool"],
        [7, 1, 1, "white_wool"],
        [8, 1, 1, "barrel[facing=up]"],
        [8, 2, 1, "lantern"],
        [6, 2, 1, "white_wool_slab"],
        [3, 1, 1, "spruce_stairs[facing=north]"],
        [2, 1, 1, "spruce_stairs[facing=north]"],
    ]);
}

function buildDoor(frame, { wood, frame: post }) {
    frame.fill([-1, 0, 0], [1, 0, 0], "polished_andesite");
    for (const side of [-1, 1]) {
        frame.fill([side * 2, 1, 0], [side * 2, 3, 0], `${post}[axis=y]`);
        frame.set(side, 3, 0, "glass_pane");
        frame.fill([side, 1, 0], [side, 2, 0], fullBlock(wood));
        frame.set(side, 1, 1, `${wood}_trapdoor[facing=south,half=bottom,open=true]`);
        frame.set(side, 2, 1, `${wood}_trapdoor[facing=south,half=top,open=true]`);
    }
    frame.set(0, 1, 0, `${wood}_door[facing=north,half=lower]`);
    frame.set(0, 2, 0, `${wood}_door[facing=north,half=upper]`);
    frame.set(0, 3, 0, "glass_pane");
}

function buildAwning(frame, { wood, frame: post }) {
    const { half, y } = AWNING;
    for (let x = -half; x <= half; x++) {
        const isRafter = Math.abs(x) === half || Math.abs(x) === 2;
        frame.set(x, y, 1, fullBlock(wood));
        frame.set(x, y, 2, isRafter ? `${post}[axis=z]` : `${wood}_slab[type=top]`);
        frame.set(x, y, 3, `${wood}_stairs[facing=north]`);
    }
    for (const side of [-1, 1]) {
        frame.set(side * half, y - 1, 1, `${wood}_stairs[facing=north,half=top]`);
        frame.set(side * half, 1, 3, "stone_bricks");
        frame.fill([side * half, 2, 3], [side * half, y - 1, 3], `${wood}_fence`);
        frame.set(side * 2, y - 1, 2, "lantern[hanging=true]");
    }
}

/** Cargo on one side, coins on the other. */
function hangScales(frame) {
    frame.fill([0, -3, 0], [0, 0, 0], "stripped_spruce_log[axis=y]");
    for (const side of [-1, 1]) {
        for (let step = 1; step <= SCALES; step++) {
            frame.set(side * step, 0, 0, `waxed_lightning_rod[facing=${side > 0 ? "east" : "west"}]`);
        }
        frame.set(side * SCALES, -1, 0, "waxed_copper_chain[axis=y]");
        frame.fill([side * SCALES - 1, -3, 0], [side * SCALES + 1, -3, 0], "waxed_cut_copper_slab[type=top]");
    }
    frame.set(SCALES, -2, 0, "barrel[facing=south]");
    frame.set(-SCALES, -2, 0, "waxed_copper_bulb[lit=true]");
}
