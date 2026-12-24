import { bed, chair } from "../../kit/furniture.js";
import { BACK, FRAME, HALF, UPPER, WALL_TOP, WOOD } from "./outfitter-plan.js";

const FLOOR = UPPER + 1;
const WALL_X = HALF - 1;
const BOLTS = ["cyan", "white", "brown", "light_gray", "orange", "light_blue"];

export function furnishSewingRoom(frame) {
    hangLamps(frame);
    storeCloth(frame);
    buildCuttingTable(frame);
    buildWeavingFrame(frame);
    buildWindowSeat(frame);
    placeSewingCorner(frame);
    bed(frame.facing("west", [WALL_X, UPPER, -8]), WOOD, "light_blue");
}

function hangLamps(frame) {
    for (const x of [-3, 3]) {
        frame.fill([x, WALL_TOP, BACK + 1], [x, WALL_TOP, -1], `${FRAME}[axis=z]`);
        for (const z of [-3, -9]) {
            frame.set(x, WALL_TOP - 1, z, "lantern[hanging=true]");
        }
    }
}

/** Bolts of cloth on two boards along the south wall. */
function storeCloth(frame) {
    BOLTS.forEach((color, index) => {
        const z = -3 - index;
        frame.set(-WALL_X, FLOOR, z, `${color}_wool`);
        frame.set(-WALL_X, FLOOR + 1, z, `${WOOD}_slab`);
        if (index % 2 === 0) {
            frame.set(-WALL_X, FLOOR + 1, z, `${WOOD}_planks`);
            frame.set(-WALL_X, FLOOR + 2, z, `${BOLTS[(index + 3) % BOLTS.length]}_wool_slab`);
        }
    });
}

/** White cloth with a cut piece of cyan on a table one can walk around. */
function buildCuttingTable(frame) {
    for (let x = -2; x <= 0; x++) {
        for (const z of [-7, -6]) {
            frame.set(x, FLOOR, z, x === -1 ? `${WOOD}_slab[type=top]` : "stripped_oak_log[axis=y]");
            frame.set(x, FLOOR + 1, z, x === 0 ? "cyan_carpet" : "white_carpet");
        }
    }
}

/** An upright loom: posts, a beam and half a finished blanket. */
function buildWeavingFrame(frame) {
    const z = BACK + 1;
    for (const x of [-WALL_X, -2]) {
        frame.fill([x, FLOOR, z], [x, FLOOR + 2, z], `${FRAME}[axis=y]`);
    }
    frame.fill([-WALL_X + 1, FLOOR + 2, z], [-3, FLOOR + 2, z], `${FRAME}[axis=x]`);
    frame.fill([-WALL_X + 1, FLOOR, z], [-3, FLOOR, z], "cyan_wool");
    frame.fill([-WALL_X + 1, FLOOR + 1, z], [-3, FLOOR + 1, z], "white_wool");
}

function buildWindowSeat(frame) {
    for (let x = -1; x <= 1; x++) {
        frame.set(x, FLOOR, -1, "cyan_wool_stairs[facing=south]");
    }
    frame.fill([-2, FLOOR, -1], [-2, FLOOR + 1, -1], "bookshelf");
    frame.fill([2, FLOOR, -1], [2, FLOOR + 1, -1], "bookshelf");
    frame.set(-2, FLOOR + 2, -1, "potted_fern");
    frame.set(2, FLOOR + 2, -1, "potted_cornflower");
}

/** Two looms with a stool and two dummies wearing coats. */
function placeSewingCorner(frame) {
    frame.set(WALL_X, FLOOR, -4, "loom[facing=west]");
    frame.set(WALL_X, FLOOR, -5, "loom[facing=west]");
    frame.set(WALL_X, FLOOR + 1, -5, "candle[candles=3,lit=true]");
    chair(frame.facing("south", [WALL_X - 1, UPPER, -4]), "dark_oak", "west");
    for (const [x, z, color] of [[4, -1, "brown"], [-4, -1, "cyan"]]) {
        frame.set(x, FLOOR, z, `${WOOD}_fence`);
        frame.set(x, FLOOR + 1, z, `${color}_wool`);
    }
}
