import { put } from "../gasthaus-garkueche/pieces.js";
import { buildRack, caskPyramid } from "./goods.js";
import { STORE } from "./store-plan.js";

const { half, back, middle, upper, eaves, well, stair } = STORE;
const FLOOR = upper + 1;

/** One long room under the rafters: windlass at the hatch, casks, bales and rolled sails. */
export function furnishLoft(frame, style) {
    setRails(frame, style);
    buildRack(frame.facing("south", [0, 0, back + 1]), { from: 5, to: half - 1, posts: [half - 1], bottom: FLOOR, top: FLOOR + 1, style });
    caskPyramid(frame.facing("south", [-2, FLOOR, -1]), 4);
    storeSails(frame, style);
    stackBales(frame);
    return [
        { name: "loft, stair head", at: [half - 1, FLOOR, -2] },
        { name: "loft, hatch", at: [half - 1, FLOOR, middle] },
        { name: "loft, middle", at: [0, FLOOR, -6] },
        { name: "loft, windlass", at: [4, FLOOR, middle] },
        { name: "loft, behind the shelf", at: [6, FLOOR, -11] },
    ];
}

function setRails(frame, { wood, frame: post }) {
    const fence = `${wood}_fence`;
    const [west, east] = [-well.half - 1, well.half + 1];
    frame.fill([west, FLOOR, well.front + 1], [east, FLOOR, well.front + 1], fence);
    for (const x of [west, east]) {
        frame.fill([x, FLOOR, well.back], [x, FLOOR, well.front], fence);
        frame.set(x, FLOOR, well.front + 1, `${post}[axis=y]`);
        frame.set(x, FLOOR + 1, well.front + 1, "lantern");
    }
    const inner = stair.rows[0] - 1;
    frame.fill([stair.from, FLOOR, inner], [stair.from + 3, FLOOR, inner], fence);
    frame.fill([stair.from, FLOOR, inner], [stair.from, FLOOR, -1], fence);
    frame.set(stair.from, FLOOR, inner, `${post}[axis=y]`);
    frame.set(stair.from, FLOOR + 1, inner, "lantern");
}

/** Rolled sails lie on trestles between the well and the lockers. */
function storeSails(frame, { wood }) {
    for (const z of [-5, -3]) {
        frame.set(-4, FLOOR, z, `${wood}_fence`);
    }
    frame.fill([-4, FLOOR + 1, -6], [-4, FLOOR + 1, -2], (x, y, z) => (z % 2 === 0 ? "white_wool" : "light_gray_wool"));
    put(frame, [[-4, FLOOR, -1, "barrel[facing=up]"], [-4, FLOOR + 1, -1, "lantern"]]);
}

function stackBales(frame) {
    put(frame, [
        [8, FLOOR, -10, "hay_block[axis=x]"],
        [8, FLOOR, -11, "hay_block[axis=z]"],
        [8, FLOOR + 1, -11, "hay_block[axis=x]"],
        [8, FLOOR + 1, -10, "lantern"],
        [3, FLOOR, -1, "brown_wool"],
        [3, FLOOR, -2, "barrel[facing=up]"],
        [3, FLOOR + 1, -1, "white_wool"],
        [3, FLOOR + 1, -2, "candle[candles=3,lit=true]"],
        [2, FLOOR, -5, "orange_wool"],
        [1, FLOOR, -5, "white_wool"],
        [1, FLOOR + 1, -5, "cyan_wool_slab"],
        [2, FLOOR, -4, "barrel[facing=up]"],
    ]);
    frame.set(6, eaves - 1, middle, "lantern[hanging=true]");
}
