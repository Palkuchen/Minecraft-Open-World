import { put } from "../gasthaus-garkueche/pieces.js";
import { PILOT } from "./pilot-plan.js";

const { half, back, upper } = PILOT;
const FLOOR = upper + 1;
const TOP = FLOOR + 3;
const WALL = 2;
const EAST = half - 1;
const FACE = -9;
const ALLEY = -10;
/** The inner row of shelves ends here. West of it lies the chamber. */
const INNER = 6;

/**
 * Secret 4. The book wall is two rows deep. At its north end one can step behind the first row,
 * follow the alley between the shelves and reach a room without windows.
 */
export function furnishChamber(frame, style) {
    raiseShelves(frame, style);
    paintSky(frame, style);
    layUnknownIsland(frame);
    furnishCorner(frame, style);
    return [
        { name: "behind the shelf", at: [EAST, FLOOR, ALLEY] },
        { name: "chart chamber", at: [4, FLOOR, -11] },
        { name: "chart chamber, at the unknown island", at: [8, FLOOR, -12] },
    ];
}

function raiseShelves(frame, { wood, frame: post }) {
    frame.fill([WALL, FLOOR, back + 1], [WALL, TOP - 1, FACE], "bookshelf");
    frame.fill([WALL, FLOOR, FACE], [EAST - 1, TOP - 1, FACE], (x, y) => ((x + 2 * y) % 5 === 0 ? "chiseled_bookshelf[facing=south,slot_0_occupied=true,slot_1_occupied=true,slot_3_occupied=true,slot_5_occupied=true]" : "bookshelf"));
    frame.fill([INNER, FLOOR, FACE - 2], [EAST, TOP - 1, FACE - 2], "bookshelf");
    for (const x of [WALL, 5, EAST - 1]) {
        frame.fill([x, FLOOR, FACE], [x, TOP - 1, FACE], `${post}[axis=y]`);
    }
    frame.fill([WALL, FLOOR, back + 1], [WALL, TOP - 1, back + 1], `${post}[axis=y]`);
    frame.fill([WALL, TOP, back + 1], [EAST, TOP, FACE], `${wood}_planks`);
    frame.fill([WALL, TOP, FACE], [EAST, TOP, FACE], `${post}[axis=x]`);
    frame.fill([WALL, TOP, back + 1], [WALL, TOP, FACE - 1], `${post}[axis=z]`);
    put(frame, [
        [3, TOP + 1, FACE, "lantern"],
        [4, TOP + 1, FACE, "barrel[facing=south]"],
        [6, TOP + 1, FACE, "waxed_weathered_copper_grate"],
        [7, TOP + 1, FACE, "candle[candles=3,lit=true]"],
        [8, TOP + 1, FACE, "barrel[facing=south]"],
        [7, TOP - 1, ALLEY, "lantern[hanging=true]"],
    ]);
}

/** Stars hang below a dark ceiling, in the figure of an anchor. */
function paintSky(frame) {
    const stars = [[3, -13], [5, -12], [4, -11], [3, -10], [5, -10]];
    frame.fill([WALL + 1, TOP, back + 1], [INNER - 1, TOP, ALLEY], "blue_concrete");
    frame.fill([INNER, TOP, back + 1], [EAST, TOP, back + 2], "blue_concrete");
    stars.forEach(([x, z]) => frame.set(x, TOP - 1, z, "end_rod[facing=down]"));
    frame.set(8, TOP - 1, back + 2, "end_rod[facing=down]");
}

/** A land that is on no other map: crystals, a dark wood and a blue light on the shore. */
function layUnknownIsland(frame) {
    const z = back + 1;
    put(frame, [
        [6, FLOOR, z, "dark_prismarine"],
        [7, FLOOR, z, "calcite"],
        [7, FLOOR + 1, z, "medium_amethyst_bud[facing=up]"],
        [8, FLOOR, z, "moss_block"],
        [8, FLOOR + 1, z, "soul_lantern"],
        [9, FLOOR, z, "warped_nylium"],
        [9, FLOOR + 1, z, "cyan_candle[candles=4]"],
    ]);
}

function furnishCorner(frame, { wood }) {
    put(frame, [
        [3, FLOOR, -13, "cartography_table"],
        [3, FLOOR + 1, -13, "white_carpet"],
        [4, FLOOR, -13, `${wood}_stairs[facing=north,half=top]`],
        [4, FLOOR + 1, -13, "candle[candles=3,lit=true]"],
        [5, FLOOR, -13, "barrel[facing=south]"],
        [5, FLOOR + 1, -13, "waxed_copper_lantern"],
        [4, FLOOR, -12, "spruce_stairs[facing=south]"],
        [3, FLOOR, -10, "barrel[facing=up]"],
        [3, FLOOR + 1, -10, "lantern"],
        [4, FLOOR, -11, "cyan_carpet"],
        [5, FLOOR, -11, "cyan_carpet"],
        [4, FLOOR, -10, "cyan_carpet"],
        [5, FLOOR, -10, "cyan_carpet"],
    ]);
}
