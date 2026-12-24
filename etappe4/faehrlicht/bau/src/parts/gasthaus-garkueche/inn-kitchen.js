import { INN } from "./inn-plan.js";
import { fullBlock } from "../../kit/styles.js";
import { pick } from "../../kit/walls.js";
import { hangLantern, put } from "./pieces.js";

const { half, back, upper, middle } = INN;
const WEST_WALL = 6;

/** Between the booth and the yard: stove, sink, chopping table and stores. */
export function furnishKitchen(frame, { wood, wall, frame: post }) {
    frame.fill([WEST_WALL, 1, back + 1], [WEST_WALL, 3, middle], (x, y, z) => pick(wall, z, y, 3));
    frame.fill([WEST_WALL, 1, middle], [half - 1, 3, middle], (x, y) => pick(wall, x, y, 4));
    frame.fill([WEST_WALL, 1, middle], [WEST_WALL, 3, middle], `${post}[axis=y]`);
    frame.set(WEST_WALL, 1, -9, `${wood}_door[facing=east,half=lower]`);
    frame.set(WEST_WALL, 2, -9, `${wood}_door[facing=east,half=upper]`);
    frame.fill([WEST_WALL + 1, 0, back + 1], [half - 1, 0, middle - 1], (x, y, z) => ((x + z) % 2 ? "polished_andesite" : "calcite"));
    frame.fill([11, 1, -12], [11, 3, -9], "bricks");
    put(frame, [
        [11, 1, -11, "smoker[facing=west,lit=true]"],
        [11, 1, -10, "furnace[facing=west,lit=false]"],
        [11, 2, -11, "air"],
        [11, 2, -10, "air"],
        [10, 3, -12, "brick_stairs[facing=east,half=top]"],
        [10, 3, -11, "brick_stairs[facing=east,half=top]"],
        [10, 3, -10, "brick_stairs[facing=east,half=top]"],
        [10, 3, -9, "brick_stairs[facing=east,half=top]"],
        [11, 2, -11, "cauldron"],
        [11, 1, -13, "barrel[facing=up]"],
        [11, 2, -13, "barrel[facing=west]"],
        [11, 1, -8, "barrel[facing=west]"],
        [11, 2, -8, "potted_fern"],
        [10, 1, -13, fullBlock("spruce")],
        [9, 1, -13, "water_cauldron[level=3]"],
        [8, 1, -13, fullBlock("spruce")],
        [10, 2, -13, "potted_azure_bluet"],
        [8, 2, -13, "cake"],
        [7, 1, -13, "barrel[facing=south]"],
        [7, 2, -13, "barrel[facing=east]"],
        [7, 3, -13, "pumpkin"],
        [7, 1, -11, "composter[level=0]"],
        [8, 1, -8, "hay_block[axis=x]"],
        [9, 1, -8, "barrel[facing=south]"],
        [8, 2, -8, "melon"],
        [9, 2, -8, "candle[candles=3,lit=true]"],
        [8, 1, -11, `${wood}_slab[type=top]`],
        [9, 1, -11, `${wood}_slab[type=top]`],
        [9, 2, -11, "heavy_weighted_pressure_plate"],
        [8, 3, -13, "hanging_roots"],
    ]);
    hangLantern(frame, [8, upper, -10]);
    return [{ name: "kitchen", at: [9, 1, -10] }];
}
