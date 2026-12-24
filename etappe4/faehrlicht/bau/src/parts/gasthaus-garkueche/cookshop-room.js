import { bench, hangLantern, longTable, put } from "./pieces.js";
import { pick } from "../../kit/walls.js";

const BEAM = 5;
const CHIMNEY_TOP = 16;

export function furnishCookshop(frame, style) {
    buildRange(frame);
    hangBeams(frame, style);
    setPantry(frame, style);
    setGuests(frame);
    return [
        { name: "cook's place", at: [0, 1, -6] },
        { name: "hatch, inside", at: [0, 1, -2] },
        { name: "guests' table", at: [3, 1, -5] },
    ];
}

/** The great range: open fire with a kettle in the middle, ovens beside it, one hood over all. */
function buildRange(frame) {
    const brick = (x, y, z) => pick(["bricks", "bricks", "bricks", "granite"], x + z * 5, y, 51);
    frame.fill([-3, 1, -11], [2, 3, -11], brick);
    frame.fill([-2, 0, -10], [1, 0, -9], "bricks");
    put(frame, [
        [-3, 1, -10, "stone_bricks"],
        [-3, 2, -10, "stone_bricks"],
        [-3, 3, -10, "stone_bricks"],
        [2, 1, -10, "stone_bricks"],
        [2, 2, -10, "stone_bricks"],
        [2, 3, -10, "stone_bricks"],
        [-2, 1, -10, "smoker[facing=south,lit=true]"],
        [-2, 2, -10, "cauldron"],
        [1, 1, -10, "furnace[facing=south,lit=true]"],
        [1, 2, -10, "water_cauldron[level=2]"],
        [-1, 1, -10, "campfire[lit=true,facing=south]"],
        [0, 1, -10, "campfire[lit=true,facing=south]"],
    ]);
    for (let x = -3; x <= 2; x++) {
        frame.set(x, 4, -9, "brick_stairs[facing=north]");
        frame.set(x, 4, -10, brick(x, 4, -10));
        frame.set(x, 4, -11, brick(x, 4, -11));
    }
    frame.fill([-1, 3, -10], [0, 3, -10], "iron_bars");
    for (let x = -2; x <= 1; x++) {
        frame.set(x, 5, -10, "brick_stairs[facing=north]");
        frame.set(x, 5, -11, brick(x, 5, -11));
    }
    frame.fill([-2, 6, -11], [1, CHIMNEY_TOP - 2, -10], brick);
    frame.fill([-2, 6, -11], [1, 6, -10], brick);
    for (let x = -2; x <= 1; x++) {
        for (const z of [-11, -10]) {
            frame.set(x, CHIMNEY_TOP - 1, z, x === -2 || x === 1 ? "brick_wall" : "bricks");
        }
    }
    for (const x of [-1, 0]) {
        frame.set(x, CHIMNEY_TOP, -10, "campfire[lit=true]");
        frame.set(x, CHIMNEY_TOP, -11, "brick_slab");
    }
}

/** Tie beams carry lamps, herbs and dried fish. */
function hangBeams(frame, { frame: post }) {
    for (const z of [-3, -7]) {
        frame.fill([-5, BEAM, z], [5, BEAM, z], `${post}[axis=x]`);
        for (const x of [-4, 0, 4]) {
            hangLantern(frame, [x, BEAM, z]);
        }
    }
    for (const x of [-5, -3, -2, 2]) {
        frame.set(x, BEAM - 1, -7, "hanging_roots");
    }
    for (const x of [-3, 2, 3]) {
        frame.set(x, BEAM - 1, -3, "hanging_roots");
    }
}

/** Fish in the south: a glass tank, boards to cut on and full baskets. */
function setPantry(frame, { wood }) {
    put(frame, [
        [-5, 1, -4, "barrel[facing=up]"],
        [-5, 2, -4, "potted_fern"],
        [-5, 1, -5, `${wood}_planks`],
        [-5, 2, -5, "heavy_weighted_pressure_plate"],
        [-5, 1, -6, "crafting_table"],
        [-5, 2, -6, "candle[candles=3,lit=true]"],
        [-5, 1, -7, `${wood}_planks`],
        [-5, 2, -7, "light_gray_carpet"],
        [-5, 1, -8, "barrel[facing=east]"],
        [-5, 2, -8, "melon"],
        [-5, 1, -9, "barrel[facing=up]"],
        [-5, 2, -9, "dried_kelp_block"],
        [-5, 1, -10, "hay_block[axis=x]"],
        [-5, 1, -11, "barrel[facing=up]"],
        [-5, 2, -11, "barrel[facing=east]"],
        [-4, 1, -11, "composter[level=0]"],
        [-5, 2, -10, "pumpkin"],
        [-5, 1, -1, "water_cauldron[level=3]"],
        [-5, 1, -2, "barrel[facing=up]"],
        [-5, 2, -2, "potted_azure_bluet"],
    ]);
}

/** One long table for eight along the north wall. */
function setGuests(frame) {
    bench(frame, [5, 1, -8], [5, -3], "spruce", "east");
    longTable(frame, [4, 1, -8], [4, -3], "dark_oak");
    put(frame, [
        [4, 2, -7, "candle[candles=3,lit=true]"],
        [4, 2, -4, "potted_oxeye_daisy"],
        [3, 1, -8, "spruce_stairs[facing=west]"],
        [3, 1, -3, "spruce_stairs[facing=west]"],
        [5, 1, -11, "barrel[facing=up]"],
        [5, 2, -11, "candle[candles=2,lit=true]"],
        [5, 1, -10, "barrel[facing=west]"],
    ]);
}
