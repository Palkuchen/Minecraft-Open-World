import { fullBlock } from "../../kit/styles.js";
import { INN } from "./inn-plan.js";
import { put } from "./pieces.js";

const { upper, eaves } = INN;
const COPPER = "waxed_oxidized_cut_copper";
const HULL_WINDOW = 3;
const PORCH = 3;

/** Porch, great window, anchor and one bay window for each front room. */
export function buildFront(frame, style) {
    buildDoor(frame, style);
    buildPorch(frame, style);
    buildGreatWindow(frame, style);
    hangAnchor(frame.facing("south", [0, eaves, 2]));
    for (const from of [-11, 8]) {
        buildOriel(frame, from, style);
    }
}

function buildDoor(frame, { wood }) {
    frame.fill([-1, 1, -1], [1, 3, 0], "air");
    frame.fill([-1, 0, -1], [1, 0, 0], "polished_andesite");
    for (const x of [-1, 1]) {
        frame.set(x, 1, -1, fullBlock(wood));
        frame.set(x, 2, -1, "glass_pane");
        frame.set(x, 3, -1, `${wood}_stairs[facing=${x < 0 ? "west" : "east"},half=top]`);
    }
    frame.set(0, 1, -1, `${wood}_door[facing=north,half=lower]`);
    frame.set(0, 2, -1, `${wood}_door[facing=north,half=upper]`);
    frame.set(0, 3, -1, fullBlock(wood));
}

/** A low roof on two heavy posts. */
function buildPorch(frame, { wood, keel, frame: beam }) {
    for (const x of [-PORCH, PORCH]) {
        frame.set(x, 1, 2, "polished_andesite");
        frame.fill([x, 2, 2], [x, 3, 2], `${keel}[axis=y]`);
        frame.set(x, 3, 1, `${wood}_stairs[facing=south,half=top]`);
    }
    for (let x = -PORCH - 1; x <= PORCH + 1; x++) {
        frame.set(x, upper, 1, fullBlock(wood));
        frame.set(x, upper, 2, `${beam}[axis=x]`);
        frame.set(x, upper, 3, `${wood}_stairs[facing=north]`);
        if (Math.abs(x) <= PORCH) {
            frame.set(x, upper + 1, 1, `${wood}_slab`);
        }
    }
    for (const x of [-2, 2]) {
        frame.set(x, PORCH, 2, `${wood}_stairs[facing=${x < 0 ? "west" : "east"},half=top]`);
    }
    frame.set(-1, 3, 1, "lantern[hanging=true]");
    frame.set(1, 3, 1, "lantern[hanging=true]");
}

/** Lights the hall from the door to the gallery. */
function buildGreatWindow(frame, { wood }) {
    for (let x = -HULL_WINDOW; x <= HULL_WINDOW; x++) {
        const state = Math.abs(x) === 1 ? "stripped_spruce_log[axis=y]" : "glass_pane";
        frame.fill([x, upper + 1, 0], [x, eaves - 2, 0], state);
        frame.setIfAir(x, eaves - 1, 1, `${wood}_stairs[facing=north,half=top]`);
    }
    for (const x of [-4, 4]) {
        frame.set(x, eaves - 1, 1, `${wood}_stairs[facing=north,half=top]`);
    }
    for (const side of [-1, 1]) {
        frame.fill([side * 5, upper + 2, 0], [side * 6, upper + 3, 0], "glass_pane");
        frame.fill([side * 5, upper + 1, 1], [side * 6, upper + 1, 1], `${wood}_trapdoor[facing=south,half=top]`);
        frame.set(side * 5, upper + 2, 1, "potted_flowering_azalea_bush");
        frame.set(side * 6, upper + 2, 1, "potted_fern");
    }
}

/** Seven wide and seven high: ring, stock, shank and two flukes. */
function hangAnchor(frame) {
    put(frame, [
        [0, 5, 0, "iron_chain[axis=y]"],
        [0, 4, 0, "waxed_oxidized_copper"],
        [-1, 4, 0, `${COPPER}_stairs[facing=east]`],
        [1, 4, 0, `${COPPER}_stairs[facing=west]`],
        [-2, 4, 0, "stripped_oak_log[axis=x]"],
        [2, 4, 0, "stripped_oak_log[axis=x]"],
        [0, 3, 0, COPPER],
        [0, 2, 0, COPPER],
        [0, 1, 0, COPPER],
        [-3, 1, 0, `${COPPER}_stairs[facing=east]`],
        [3, 1, 0, `${COPPER}_stairs[facing=west]`],
        [-3, 0, 0, COPPER],
        [3, 0, 0, COPPER],
        [0, 0, 0, COPPER],
        [-3, -1, 0, `${COPPER}_stairs[facing=east,half=top]`],
        [3, -1, 0, `${COPPER}_stairs[facing=west,half=top]`],
        [-2, -1, 0, COPPER],
        [-1, -1, 0, COPPER],
        [0, -1, 0, COPPER],
        [1, -1, 0, COPPER],
        [2, -1, 0, COPPER],
    ]);
}

/** Four wide on brackets. Inside it is the window seat of the room. */
function buildOriel(frame, from, { wood, frame: post }) {
    const to = from + 3;
    frame.fill([from + 1, upper + 1, 0], [to - 1, eaves - 2, 0], "air");
    for (let x = from; x <= to; x++) {
        const corner = x === from || x === to;
        frame.set(x, upper - 1, 1, "spruce_stairs[facing=north,half=top]");
        frame.set(x, upper, 1, "stripped_spruce_log[axis=x]");
        frame.set(x, upper + 1, 1, corner ? `${post}[axis=y]` : "calcite");
        frame.fill([x, upper + 2, 1], [x, eaves - 2, 1], corner ? `${post}[axis=y]` : "glass_pane");
        frame.set(x, eaves - 1, 1, corner ? `${post}[axis=y]` : "smooth_sandstone");
        if (corner) {
            frame.set(x, upper + 1, 2, `${wood}_trapdoor[facing=south,half=top]`);
        } else {
            frame.set(x, upper + 1, 2, `${wood}_trapdoor[facing=south,half=top]`);
            frame.set(x, upper + 2, 2, x % 2 ? "potted_oxeye_daisy" : "potted_azure_bluet");
            frame.set(x, upper + 1, 0, "spruce_slab");
        }
    }
}
