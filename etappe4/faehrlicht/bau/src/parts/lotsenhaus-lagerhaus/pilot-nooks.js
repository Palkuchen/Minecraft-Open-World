import { bench, longTable, put } from "../gasthaus-garkueche/pieces.js";
import { PILOT } from "./pilot-plan.js";

const { half, middle, upper } = PILOT;
const WALL = -half + 1;
const OPEN = -6;
const SEAT = "spruce";

/** Places to plan a journey: eight at the back, six in the middle, two at the front window. The tower has room for three. */
export function furnishNooks(frame, style) {
    buildScreen(frame, middle, style);
    buildScreen(frame, middle + 5, style);
    furnishLargeNook(frame, style);
    furnishMiddleNook(frame, style);
    furnishWindowSeat(frame, style);
    return [
        { name: "nook for eight", at: [OPEN, 1, -9] },
        { name: "nook for six", at: [OPEN + 1, 1, -5] },
        { name: "seat at the front window", at: [6, 1, -2] },
    ];
}

/** A light screen of posts and lattice between two groups. */
function buildScreen(frame, z, { wood, frame: post }) {
    frame.fill([OPEN, 1, z], [OPEN, upper - 1, z], `${post}[axis=y]`);
    for (let x = WALL; x < OPEN; x++) {
        if (!frame.isAir(x, 1, z)) {
            continue;
        }
        frame.set(x, 1, z, `${wood}_planks`);
        frame.set(x, 2, z, `${wood}_fence`);
        frame.set(x, 3, z, `${wood}_stairs[facing=north,half=top]`);
    }
}

function furnishLargeNook(frame, { wood }) {
    bench(frame, [WALL, 1, -12], [WALL, -9], SEAT, "west");
    bench(frame, [WALL + 1, 1, -13], [OPEN - 1, -13], SEAT, "north");
    bench(frame, [WALL + 1, 1, -8], [OPEN - 1, -8], SEAT, "south");
    longTable(frame, [WALL + 1, 1, -11], [OPEN - 1, -10], wood);
    put(frame, [
        [WALL, 1, -13, "bookshelf"],
        [WALL, 2, -13, "lantern"],
        [WALL, 1, -8, "bookshelf"],
        [WALL, 2, -8, "potted_allium"],
        [OPEN, 1, -13, "barrel[facing=up]"],
        [OPEN, 2, -13, "lantern"],
        [WALL + 1, 2, -11, "white_carpet"],
        [WALL + 1, 2, -10, "white_carpet"],
        [OPEN - 1, 2, -10, "candle[candles=3,lit=true]"],
    ]);
}

function furnishMiddleNook(frame, { wood }) {
    bench(frame, [WALL, 1, -6], [OPEN - 1, -6], SEAT, "north");
    bench(frame, [WALL, 1, -3], [OPEN - 1, -3], SEAT, "south");
    longTable(frame, [WALL, 1, -5], [OPEN - 1, -4], wood);
    put(frame, [
        [WALL, 2, -5, "lantern"],
        [WALL + 1, 2, -4, "white_carpet"],
        [OPEN - 1, 2, -5, "candle[candles=2,lit=true]"],
    ]);
}

function furnishWindowSeat(frame, { wood }) {
    put(frame, [
        [5, 1, -1, `${SEAT}_stairs[facing=west]`],
        [6, 1, -1, `${wood}_fence`],
        [6, 2, -1, `${wood}_pressure_plate`],
        [7, 1, -1, `${SEAT}_stairs[facing=east]`],
        [4, 1, -1, "barrel[facing=up]"],
        [4, 2, -1, "candle[candles=2,lit=true]"],
        [8, 1, -1, "barrel[facing=up]"],
        [8, 2, -1, "potted_fern"],
        [9, 1, -1, "bookshelf"],
        [9, 2, -1, "lantern"],
    ]);
}
