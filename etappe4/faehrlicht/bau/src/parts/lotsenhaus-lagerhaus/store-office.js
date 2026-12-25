import { hangLantern, put } from "../gasthaus-garkueche/pieces.js";
import { STORE } from "./store-plan.js";

const { half, back, upper, office } = STORE;
const DOOR = 6;
const EAST = half - 1;

/** A glazed corner with ledgers, safe and a desk at the window. */
export function furnishOffice(frame, { wood, frame: post }) {
    const { west, front } = office;
    for (let x = west; x <= EAST; x++) {
        glaze(frame, x, front, x === west || x === DOOR - 1 || x === DOOR + 1, { wood, post });
    }
    for (let z = back + 2; z < front; z++) {
        glaze(frame, west, z, z === back + 2, { wood, post });
    }
    frame.fill([DOOR, 1, front], [DOOR, 2, front], "air");
    hangLantern(frame, [DOOR, upper, front - 2]);
    put(frame, [
        [8, 1, -13, "bookshelf"],
        [8, 2, -13, "bookshelf"],
        [8, 3, -13, "candle[candles=2,lit=true]"],
        [5, 1, -13, "bookshelf"],
        [5, 2, -13, "lantern"],
        [6, 1, -13, `${wood}_stairs[facing=north,half=top]`],
        [7, 1, -13, `${wood}_stairs[facing=north,half=top]`],
        [6, 2, -13, "white_carpet"],
        [7, 2, -13, "candle[candles=3,lit=true]"],
        [7, 1, -12, "spruce_stairs[facing=south]"],
        [8, 1, -11, "iron_block"],
        [8, 2, -11, "potted_fern"],
        [8, 1, -10, "barrel[facing=west]"],
        [8, 2, -10, "waxed_copper_lantern"],
    ]);
    return [{ name: "office", at: [DOOR, 1, front - 1] }];
}

function glaze(frame, x, z, isPost, { wood, post }) {
    frame.set(x, 1, z, isPost ? `${post}[axis=y]` : `${wood}_planks`);
    frame.set(x, 2, z, isPost ? `${post}[axis=y]` : "glass_pane");
    frame.set(x, 3, z, isPost ? `${post}[axis=y]` : `${wood}_slab[type=top]`);
}
