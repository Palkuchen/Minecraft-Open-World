import { hangLantern, put } from "../gasthaus-garkueche/pieces.js";
import { PILOT } from "./pilot-plan.js";

const { back, upper, stair, backDoor } = PILOT;
const CEILING = upper;
const LAMPS = [[0, -3], [-4, -6], [-4, -10], [0, -8], [1, -11], [7, -11], [9, -8], [4, -7]];

/** Desk of the pilot in the middle, map table to the north, stair and hearth at the back. */
export function furnishHall(frame, style) {
    climb(frame, style);
    buildDesk(frame, style);
    buildHearth(frame, style);
    LAMPS.forEach(([x, z]) => hangLantern(frame, [x, CEILING, z]));
    hangMapLamp(frame, style);
    return [
        { name: "hall behind the door", at: [0, 1, -2] },
        { name: "place of the pilot", at: [0, 1, -7] },
        { name: "map table, south side", at: [2, 1, -7] },
        { name: "map table, north side", at: [9, 1, -6] },
        { name: "map table, west side", at: [6, 1, -11] },
        { name: "back door, inside", at: [backDoor, 1, back + 1] },
    ];
}

/** Two wide along the back wall. */
function climb(frame, { wood }) {
    const [near, far] = stair.rows;
    for (let step = 0; step < upper; step++) {
        const x = stair.from + step;
        for (const z of [near, far]) {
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
        [-1, 1, far, "barrel[facing=south]"],
        [0, 1, far, "barrel[facing=south]"],
        [0, 2, far, "barrel[facing=south]"],
        [1, 1, near, "bookshelf"],
        [1, 2, near, "bookshelf"],
        [2, 1, near, "bookshelf"],
        [2, 2, near, "bookshelf"],
        [1, 3, near, "candle[candles=3,lit=true]"],
        [2, 3, near, "potted_fern"],
    ]);
}

/** Open towards the map, so that the pilot can step to the table. */
function buildDesk(frame, { wood, frame: post }) {
    for (let x = -2; x <= 0; x++) {
        frame.set(x, 1, -5, `${wood}_stairs[facing=south,half=top]`);
    }
    for (const x of [-3, 1]) {
        frame.set(x, 1, -5, `${post}[axis=y]`);
    }
    put(frame, [
        [-3, 1, -6, `${wood}_stairs[facing=west,half=top]`],
        [-3, 1, -7, `${post}[axis=y]`],
        [1, 2, -5, "lantern"],
        [-1, 2, -5, "white_carpet"],
        [-2, 2, -5, "candle[candles=2,lit=true]"],
        [-3, 2, -5, "potted_azure_bluet"],
        [-3, 2, -7, "waxed_copper_lantern"],
        [-3, 1, -9, "cartography_table"],
        [-2, 1, -9, "bookshelf"],
        [-1, 1, -9, "bookshelf"],
        [0, 1, -9, "lectern[facing=south]"],
        [-2, 2, -9, "potted_fern"],
        [-1, 2, -9, "waxed_lightning_rod[facing=up]"],
    ]);
}

/** The fire burns inside the wall, the stack rises outside. Two seats for those who wait. */
function buildHearth(frame, { wood }) {
    const x = 7;
    frame.fill([x - 1, 1, back], [x + 1, 3, back], "stone_bricks");
    frame.fill([x - 1, 0, back + 1], [x + 1, 0, back + 1], "polished_andesite");
    put(frame, [
        [x, 0, back, "bricks"],
        [x, 1, back, "campfire[lit=true,facing=south]"],
        [x, 2, back, "air"],
        [x - 1, 3, back + 1, `${wood}_stairs[facing=north,half=top]`],
        [x, 3, back + 1, `${wood}_stairs[facing=north,half=top]`],
        [x + 1, 3, back + 1, `${wood}_stairs[facing=north,half=top]`],
        [x - 3, 1, back + 1, "spruce_stairs[facing=west]"],
        [x + 2, 1, back + 1, "spruce_stairs[facing=east]"],
        [x - 2, 1, back + 1, "barrel[facing=up]"],
        [x - 2, 2, back + 1, "candle[candles=3,lit=true]"],
    ]);
}

/** Hangs from the keel through the opening and lights the city on the map. */
function hangMapLamp(frame, { frame: beam }) {
    const [x, z] = [6, -4];
    const y = 7;
    for (let top = y + 1; frame.isAir(x, top, z); top++) {
        frame.set(x, top, z, "iron_chain[axis=y]");
    }
    frame.set(x, y, z, `${beam}[axis=y]`);
    for (const [dx, dz] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
        frame.set(x + dx, y, z + dz, "spruce_fence");
        frame.set(x + dx, y - 1, z + dz, "waxed_copper_lantern[hanging=true]");
    }
}

