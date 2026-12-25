import { hangLantern, put } from "../gasthaus-garkueche/pieces.js";
import { STORE } from "./store-plan.js";

const { half, back, upper, partition, backDoor } = STORE;
const WALL = -half + 1;
const FRONT = WALL + 1;
/** Every locker is two blocks wide and closed by a gate. The number of candles is its number. */
const LOCKERS = [-13, -10, -7, -4];
const COLORS = ["cyan", "orange", "white", "light_blue"];
const ENTRANCE = [-3, -2];

/** Lockers for the belongings of travellers, on both floors along the southern wall. */
export function furnishLockers(frame, style) {
    buildPartition(frame, style);
    for (const base of [0, upper]) {
        LOCKERS.forEach((z, index) => buildLocker(frame, base, z, index, style));
        closeRow(frame, base, style);
    }
    for (const z of [-12, -8, -4]) {
        hangLantern(frame, [-5, upper, z]);
    }
    return [
        { name: "lockers, entrance", at: [-5, 1, ENTRANCE[0]] },
        { name: "lockers, far end", at: [-6, 1, -12] },
        { name: "lockers in the loft", at: [-6, upper + 1, -10] },
        { name: "back door, inside", at: [backDoor, 1, back + 1] },
    ];
}

function buildLocker(frame, base, z, index, { wood, frame: post }) {
    const color = COLORS[index];
    for (const place of [z, z + 1]) {
        frame.set(WALL, base + 1, place, "barrel[facing=east]");
        frame.set(WALL, base + 2, place, `${wood}_slab[type=top]`);
    }
    put(frame, [
        [WALL, base + 3, z, base ? `${color}_wool_slab` : "barrel[facing=east]"],
        [WALL, base + 3, z + 1, `${color}_candle[candles=${index + 1},lit=true]`],
        [FRONT, base + 1, z, `${wood}_fence`],
        [FRONT, base + 1, z + 1, `${wood}_fence_gate[facing=east]`],
    ]);
    frame.fill([FRONT, base + 1, z + 2], [FRONT, base + 3, z + 2], `${post}[axis=y]`);
    frame.fill([WALL, base + 1, z + 2], [WALL, base + 3, z + 2], `${wood}_planks`);
}

function closeRow(frame, base, { wood }) {
    put(frame, [
        [WALL, base + 1, -1, "barrel[facing=up]"],
        [WALL, base + 2, -1, "lantern"],
        [FRONT, base + 1, -1, `${wood}_stairs[facing=south]`],
    ]);
}

/** Small drawers face the lockers. Above them the light of the hall falls through a lattice. */
function buildPartition(frame, { wood, frame: post }) {
    for (let z = back + 2; z <= -1; z++) {
        if (ENTRANCE.includes(z)) {
            frame.set(partition, 3, z, `${wood}_slab[type=top]`);
            continue;
        }
        const isPost = z % 3 === 1 - 2 || z === ENTRANCE[0] - 1;
        frame.fill([partition, 1, z], [partition, 2, z], isPost ? `${post}[axis=y]` : "barrel[facing=west]");
        frame.set(partition, 3, z, isPost ? `${post}[axis=y]` : `${wood}_fence`);
    }
}
