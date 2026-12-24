import { fullBlock } from "../../kit/styles.js";
import { INN } from "./inn-plan.js";
import { bench, hangLantern, longTable, put, smallTable } from "./pieces.js";

const { half, back, upper } = INN;
const COUNTER = -5;
const SHELF = -8;
const BAR = 3;
const HEARTH = { x: -half + 1, z: -10 };

export function furnishTaproom(frame, style) {
    layFloor(frame);
    buildBar(frame, style);
    buildHearth(frame);
    setTables(frame, style);
    buildStair(frame, style);
    furnishPassage(frame);
    return [
        { name: "taproom at the door", at: [0, 1, -3] },
        { name: "behind the bar", at: [0, 1, -7] },
        { name: "hearth", at: [-7, 1, -10] },
        { name: "long table", at: [-7, 1, -5] },
        { name: "booth", at: [6, 1, -3] },
        { name: "passage behind the bar", at: [0, 1, -10] },
    ];
}

/** Stone where boots and barrels go, boards where people sit. */
function layFloor(frame) {
    for (let x = -5; x <= 5; x++) {
        for (let z = back + 1; z <= -2; z++) {
            frame.set(x, 0, z, (x + z) % 2 === 0 ? "polished_andesite" : "stone_bricks");
        }
    }
    frame.fill([-half + 1, 0, -12], [-half + 2, 0, -8], "polished_tuff");
}

/** A counter around the innkeeper, who stands in the middle of the house. */
function buildBar(frame, { wood, frame: post }) {
    for (let x = -BAR; x <= BAR; x++) {
        frame.set(x, 1, COUNTER, x % 3 === 0 ? `${post}[axis=y]` : fullBlock("spruce"));
    }
    frame.set(-BAR, 1, COUNTER - 1, fullBlock(wood));
    frame.set(-BAR, 1, COUNTER - 2, fullBlock(wood));
    frame.set(BAR, 1, COUNTER - 1, fullBlock(wood));
    frame.set(BAR, 1, COUNTER - 2, `${wood}_fence_gate[facing=east]`);
    for (const x of [-2, 0, 2]) {
        frame.set(x, 1, COUNTER + 1, "spruce_slab");
    }
    put(frame, [[-3, 2, COUNTER, "lantern"], [3, 2, COUNTER, "potted_oxeye_daisy"], [1, 2, COUNTER, "candle[candles=2,lit=true]"], [-1, 2, COUNTER, "light_weighted_pressure_plate"]]);
    buildBackBar(frame, { wood, post });
}

/** Casks below, bottles and pots on boards above. */
function buildBackBar(frame, { wood, post }) {
    const bottles = ["potted_fern", "lantern", "barrel[facing=south]", "lantern", "potted_allium"];
    frame.fill([-BAR, 1, SHELF - 1], [BAR, 3, SHELF - 1], (x, y) => (x % 3 === 0 ? `${post}[axis=y]` : y === 1 ? fullBlock(wood) : "smooth_sandstone"));
    for (const x of [-BAR, BAR]) {
        frame.fill([x, 1, SHELF], [x, 3, SHELF], `${post}[axis=y]`);
    }
    bottles.forEach((thing, index) => {
        const x = index - 2;
        frame.set(x, 1, SHELF, index % 2 ? "barrel[facing=south]" : "stripped_oak_log[axis=z]");
        frame.set(x, 2, SHELF, thing);
        frame.set(x, 3, SHELF, "spruce_stairs[facing=north,half=top]");
    });
}

/** Five wide in the gable wall. Its flue runs up through the guest room. */
function buildHearth(frame) {
    const { x, z } = HEARTH;
    frame.fill([x - 1, 1, z - 2], [x - 1, 3, z + 2], "bricks");
    for (const side of [-2, 2]) {
        frame.fill([x, 1, z + side], [x, 3, z + side], "stone_bricks");
        frame.set(x + 1, 3, z + side, "stone_brick_stairs[facing=west,half=top]");
    }
    frame.fill([x, 3, z - 1], [x, 3, z + 1], "stone_brick_stairs[facing=west,half=top]");
    frame.fill([x + 1, 3, z - 1], [x + 1, 3, z + 1], "spruce_slab[type=top]");
    frame.fill([x, 0, z - 1], [x, 0, z + 1], "bricks");
    frame.set(x, 1, z, "campfire[lit=true,facing=east]");
    frame.set(x, 1, z - 1, "spruce_log[axis=x]");
    frame.set(x, 1, z + 1, "spruce_log[axis=x]");
    frame.fill([x, 4, z - 1], [x, 4, z + 1], "bricks");
}

/** Groups of eight, six, three and two. The bar has room for three more. */
function setTables(frame, { wood }) {
    bench(frame, [-11, 1, -6], [-11, -3], "spruce", "west");
    longTable(frame, [-10, 1, -6], [-9, -3], wood);
    bench(frame, [-8, 1, -6], [-8, -3], "spruce", "east");
    put(frame, [[-10, 2, -5, "candle[candles=3,lit=true]"], [-9, 2, -3, "potted_cornflower"]]);

    bench(frame, [8, 1, -6], [10, -6], "spruce", "north");
    longTable(frame, [8, 1, -5], [10, -4], wood);
    bench(frame, [8, 1, -3], [10, -3], "spruce", "south");
    put(frame, [[9, 2, -4, "candle[candles=3,lit=true]"], [10, 2, -5, "potted_oxeye_daisy"]]);
    put(frame, [[11, 1, -6, "barrel[facing=up]"], [11, 2, -6, "potted_fern"], [11, 1, -2, "barrel[facing=west]"]]);

    for (const z of [-11, -9]) {
        frame.set(-8, 1, z, "spruce_stairs[facing=east]");
    }
    frame.set(-9, 1, -12, "spruce_stairs[facing=north]");
    smallTable(frame, [-8, 1, -10], wood);
    put(frame, [[-11, 1, -13, "spruce_log[axis=z]"], [-10, 1, -13, "spruce_log[axis=z]"], [-11, 2, -13, "spruce_log[axis=z]"]]);
    put(frame, [[-7, 1, -13, "barrel[facing=up]"], [-7, 2, -13, "candle[candles=2,lit=true]"]]);

    smallTable(frame, [-5, 1, -2], wood);
    frame.set(-6, 1, -2, "spruce_stairs[facing=west]");
    frame.set(-4, 1, -2, "spruce_stairs[facing=east]");

    for (const [x, z] of [[-9, -7], [-6, -4], [-6, -11], [9, -4], [6, -5], [5, -9], [-4, -10], [-9, -13]]) {
        hangLantern(frame, [x, upper, z]);
    }
}

/** Climbs along the back wall towards the hearth. */
function buildStair(frame, { frame: post }) {
    const { bottom, rows } = INN.stair;
    for (const z of rows) {
        for (let step = 1; step <= upper; step++) {
            const x = bottom - step + 1;
            frame.set(x, upper, z, step === upper ? "spruce_stairs[facing=west]" : "air");
            frame.set(x, step, z, "spruce_stairs[facing=west]");
            if (step > 1) {
                frame.set(x, step - 1, z, step === upper ? "spruce_planks" : "spruce_stairs[facing=east,half=top]");
            }
        }
    }
    frame.fill([1, 1, rows[1]], [1, 2, rows[1]], "barrel[facing=south]");
    frame.set(2, 1, rows[1], "barrel[facing=south]");
    frame.fill([0, 1, rows[1]], [0, 3, rows[1]], `${post}[axis=y]`);
    frame.fill([0, 1, rows[0]], [0, 3, rows[0]], "spruce_planks");
}

/** Where the barrels come in: from the yard straight to the bar. */
function furnishPassage(frame) {
    put(frame, [
        [-1, 1, -13, "barrel[facing=up]"],
        [-1, 2, -13, "barrel[facing=south]"],
        [-1, 1, -12, "barrel[facing=west]"],
        [-1, 2, -12, "candle[candles=2,lit=true]"],
        [-5, 1, -13, "composter[level=0]"],
    ]);
}
