import { backpack, ropeCoil } from "./goods.js";
import { BACK, HALF, UPPER, WOOD } from "./outfitter-plan.js";

const COUNTER_Z = -4;
const RACK_Z = -8;
const WALL_X = HALF - 1;
const LAMPS = ["lantern", "waxed_copper_lantern", "soul_lantern", "lantern", "waxed_oxidized_copper_lantern"];

export function furnishShop(frame) {
    buildCounter(frame);
    buildRack(frame);
    buildRopeWall(frame);
    buildLampWall(frame);
    layMaps(frame);
    buildStair(frame);
    for (const [x, z] of [[-3, -5], [3, -5], [0, -6], [-2, -10]]) {
        frame.set(x, UPPER - 1, z, "lantern[hanging=true]");
    }
}

function buildCounter(frame) {
    for (let x = -2; x <= 2; x++) {
        frame.set(x, 1, COUNTER_Z, x % 2 === 0 ? "dark_oak_planks" : "barrel[facing=south]");
    }
    for (const x of [-2, 2]) {
        frame.set(x, 1, COUNTER_Z - 1, "dark_oak_planks");
    }
    ropeCoil(frame.facing("south", [-2, 2, COUNTER_Z]));
    frame.set(-1, 2, COUNTER_Z, "white_carpet");
    frame.set(0, 2, COUNTER_Z, "light_blue_carpet");
    frame.set(1, 2, COUNTER_Z, "candle[candles=3,lit=true]");
    frame.set(2, 2, COUNTER_Z, "waxed_copper_lantern");
}

/** Backpacks and bags behind the counter. */
function buildRack(frame) {
    frame.fill([-3, 1, RACK_Z], [-3, 3, RACK_Z], "stripped_spruce_log[axis=y]");
    frame.fill([3, 1, RACK_Z], [3, 3, RACK_Z], "stripped_spruce_log[axis=y]");
    frame.fill([-2, 1, RACK_Z], [2, 1, RACK_Z], "barrel[facing=south]");
    [["brown", -2], ["orange", 0], ["cyan", 2]].forEach(([color, x]) => backpack(frame.facing("south", [x, 2, RACK_Z]), color));
    ropeCoil(frame.facing("south", [-1, 2, RACK_Z]));
    frame.set(1, 2, RACK_Z, "lantern");
    frame.fill([-2, 1, RACK_Z - 1], [2, 3, RACK_Z - 1], (x, y) => (y === 2 && Math.abs(x) === 1 ? "bookshelf" : `${WOOD}_planks`));
}

/** Spools under the ceiling with ropes that hang down to their coils. */
function buildRopeWall(frame) {
    for (const z of [-3, -4, -5, -6]) {
        frame.set(-WALL_X, 3, z, "stripped_oak_log[axis=x]");
        frame.set(-WALL_X, 2, z, "iron_chain");
        if (z % 2 === 0) {
            ropeCoil(frame.facing("south", [-WALL_X, 1, z]), "y");
        } else {
            frame.set(-WALL_X, 1, z, "barrel[facing=east]");
        }
    }
}

function buildLampWall(frame) {
    LAMPS.forEach((lamp, index) => {
        const z = -3 - index;
        frame.set(WALL_X, 1, z, "barrel[facing=west]");
        frame.set(WALL_X, 2, z, lamp);
    });
}

/** A chart of the bay lies on the table, the finished maps stand in the case next to it. */
function layMaps(frame) {
    const chart = [["blue", "light_blue"], ["cyan", "green"], ["blue", "yellow"]];
    chart.forEach((row, index) => row.forEach((color, across) => {
        frame.set(across - WALL_X, 1, BACK + 1 + index, "stripped_dark_oak_log[axis=x]");
        frame.set(across - WALL_X, 2, BACK + 1 + index, `${color}_carpet`);
    }));
    frame.set(-WALL_X, 1, RACK_Z, "cartography_table");
    frame.set(-WALL_X, 2, RACK_Z, "candle[candles=3,lit=true]");
    frame.set(-1, 1, BACK + 1, "lectern[facing=south]");
}

/** Climbs along the back wall to the south. */
function buildStair(frame) {
    const z = BACK + 1;
    for (let step = 0; step < UPPER; step++) {
        const x = UPPER - step;
        frame.set(x, UPPER, z, "air");
        frame.set(x, step + 1, z, `${WOOD}_stairs[facing=west]`);
        if (step > 0) {
            frame.set(x, step, z, `${WOOD}_stairs[facing=east,half=top]`);
            frame.set(x + 1, UPPER + 1, z + 1, `${WOOD}_fence`);
        }
    }
    frame.set(WALL_X, UPPER + 1, z, `${WOOD}_fence`);
    frame.set(WALL_X, UPPER + 1, z + 1, `${WOOD}_fence`);
}
