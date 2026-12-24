import { hangLantern, put } from "../gasthaus-garkueche/pieces.js";
import { buildRack } from "./goods.js";
import { STORE } from "./store-plan.js";

const { half, back, middle, upper, eaves, well, stair, gate } = STORE;
const COUNTER = { z: -5, half: 3 };
const LAMPS = [[-3, -7], [3, -7], [7, -4], [3, -2], [6, -7], [-3, -2]];

/** Queue, counter and behind it the shelves that reach from the ground to the rafters. */
export function furnishStoreHall(frame, style) {
    climb(frame, style);
    buildCounter(frame, style);
    buildRopes(frame, style);
    buildRack(frame.facing("south", [0, 0, back + 1]), { from: -4, to: 4, posts: [-4, 0, 4], bottom: 1, top: eaves - 1, style });
    frame.fill([0, 1, back + 2], [0, eaves - 1, back + 2], "ladder[facing=south]");
    LAMPS.forEach(([x, z]) => hangLantern(frame, [x, upper, z]));
    stackFreight(frame, style);
    return [
        { name: "hall behind the door", at: [0, 1, -2] },
        { name: "in front of the counter", at: [0, 1, -4] },
        { name: "place of the storekeeper", at: [0, 1, middle] },
        { name: "high shelves", at: [2, 1, -11] },
        { name: "gate to the square", at: [half, 1, middle] },
        { name: "in front of the gate", at: [half + 2, 1, middle] },
    ];
}

/** Two wide along the front wall. */
function climb(frame, { wood }) {
    for (let step = 0; step < upper; step++) {
        const x = stair.from + step;
        for (const z of stair.rows) {
            frame.set(x, step + 1, z, `${wood}_stairs[facing=east]`);
            if (step > 0) {
                frame.set(x, step, z, `${wood}_stairs[facing=west,half=top]`);
            }
            if (step < upper - 1) {
                frame.set(x, upper, z, "air");
            }
        }
    }
    put(frame, [
        [6, 1, -2, "barrel[facing=north]"],
        [7, 1, -2, "barrel[facing=north]"],
        [7, 2, -2, "barrel[facing=north]"],
        [8, 1, -2, "hay_block[axis=x]"],
        [8, 1, -1, "barrel[facing=up]"],
        [8, 2, -2, "brown_wool"],
    ]);
}

function buildCounter(frame, { wood, frame: post }) {
    const { z, half: reach } = COUNTER;
    for (let x = 1 - reach; x < reach; x++) {
        frame.set(x, 1, z, `${wood}_stairs[facing=south,half=top]`);
    }
    for (const x of [-reach, reach]) {
        frame.set(x, 1, z, `${post}[axis=y]`);
        frame.set(x, 2, z, `${wood}_fence`);
        frame.set(x, 3, z, `${wood}_fence`);
        frame.set(x, 1, z - 1, `${wood}_stairs[facing=${x < 0 ? "west" : "east"},half=top]`);
    }
    put(frame, [
        [-2, 2, z, "lantern"],
        [-1, 2, z, "white_carpet"],
        [1, 2, z, "waxed_lightning_rod[facing=up]"],
        [2, 2, z, "candle[candles=3,lit=true]"],
        [reach, 2, z - 1, "potted_fern"],
        [-reach, 2, z - 1, "white_carpet"],
        [2, 1, middle, "lectern[facing=south]"],
        [-2, 1, middle - 1, "spruce_stairs[facing=west]"],
    ]);
}

/** Ropes between two posts leave a lane in front of the counter for those who wait. */
function buildRopes(frame) {
    for (const x of [-2, 2]) {
        frame.set(x, 1, -2, "spruce_fence");
        frame.set(x, 1, -3, "spruce_fence");
        frame.set(x, 2, -2, x < 0 ? "lantern" : "potted_cornflower");
    }
}

/** What came in through the gate today: a hand cart and bales that nobody has sorted yet. */
function stackFreight(frame, { wood }) {
    put(frame, [
        [8, 1, -4, "barrel[facing=west]"],
        [8, 1, -3, "barrel[facing=up]"],
        [8, 2, -4, "white_wool"],
        [7, 1, -4, "cyan_wool"],
        [8, 2, -3, "candle[candles=2,lit=true]"],
        [5, 1, -4, `${wood}_slab[type=top]`],
        [4, 1, -4, `${wood}_slab[type=top]`],
        [5, 2, -4, "barrel[facing=up]"],
        [4, 2, -4, "white_wool_slab"],
        [5, 1, -3, "grindstone[face=floor,facing=south]"],
        [well.half + 1, 1, gate.from - 1, "barrel[facing=up]"],
        [well.half + 1, 2, gate.from - 1, "lantern"],
    ]);
}
