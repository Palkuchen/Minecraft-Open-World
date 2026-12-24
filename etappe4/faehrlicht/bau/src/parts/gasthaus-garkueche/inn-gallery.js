import { INN } from "./inn-plan.js";
import { bench, hangLantern, longTable, put } from "./pieces.js";

const { back, upper, opening, stair } = INN;
const FLOOR = upper + 1;
const RAIL = opening.half + 1;
const KEEL = 17;

/** A ring around the open hall with seats at the back. All four guest rooms open onto it. */
export function furnishGallery(frame, style) {
    openHall(frame, style);
    setRail(frame, style);
    furnishLounge(frame, style);
    hangChandelier(frame, style);
    return [
        { name: "gallery, stair head", at: [0, FLOOR, -12] },
        { name: "gallery, view into the taproom", at: [0, FLOOR, -9] },
        { name: "gallery, south side", at: [-5, FLOOR, -2] },
        { name: "gallery, north side", at: [5, FLOOR, -2] },
        { name: "gallery, reading corner", at: [6, FLOOR, -11] },
    ];
}

function openHall(frame, { frame: beam }) {
    frame.fill([-opening.half, upper, opening.back], [opening.half, upper, -1], "air");
    frame.fill([-RAIL, upper, opening.back - 1], [RAIL, upper, opening.back - 1], `${beam}[axis=x]`);
    for (const x of [-RAIL, RAIL]) {
        frame.fill([x, upper, opening.back], [x, upper, -1], `${beam}[axis=z]`);
        frame.fill([x, 1, opening.back - 1], [x, upper - 1, opening.back - 1], `${beam}[axis=y]`);
    }
}

function setRail(frame, { wood, frame: post }) {
    const fence = `${wood}_fence`;
    frame.fill([-RAIL, FLOOR, opening.back - 1], [RAIL, FLOOR, opening.back - 1], fence);
    for (const x of [-RAIL, RAIL]) {
        frame.fill([x, FLOOR, opening.back], [x, FLOOR, -1], fence);
        frame.set(x, FLOOR, opening.back - 1, `${post}[axis=y]`);
        frame.set(x, FLOOR + 1, opening.back - 1, "lantern");
        frame.set(x, FLOOR, -3, `${post}[axis=y]`);
        frame.set(x, FLOOR + 1, -3, "lantern");
    }
    const rim = stair.rows[1] + 1;
    frame.fill([1, FLOOR, rim], [stair.bottom, FLOOR, rim], fence);
    frame.fill([stair.bottom + 1, FLOOR, rim], [stair.bottom + 1, FLOOR, stair.rows[0]], fence);
    frame.set(1, FLOOR, rim, `${post}[axis=y]`);
    frame.set(1, FLOOR + 1, rim, "lantern");
}

/** Four guests at the table, two at the window seats, books beside them. */
function furnishLounge(frame, { wood }) {
    longTable(frame, [-4, FLOOR, -12], [-3, -12], wood);
    bench(frame, [-4, FLOOR, -13], [-3, -13], "spruce", "north");
    put(frame, [
        [-2, FLOOR, -12, "spruce_stairs[facing=east]"],
        [-5, FLOOR, -12, "spruce_stairs[facing=west]"],
        [-4, FLOOR + 1, -12, "candle[candles=3,lit=true]"],
        [6, FLOOR, -13, "barrel[facing=up]"],
        [6, FLOOR + 1, -13, "candle[candles=4,lit=true]"],
        [6, FLOOR, -12, "spruce_stairs[facing=north]"],
        [6, FLOOR, -8, "bookshelf"],
        [6, FLOOR + 1, -8, "bookshelf"],
        [6, FLOOR + 2, -8, "potted_fern"],
        [6, FLOOR, -7, "bookshelf"],
        [6, FLOOR + 1, -7, "potted_flowering_azalea_bush"],
        [-6, FLOOR, -7, "barrel[facing=up]"],
        [-6, FLOOR + 1, -7, "potted_allium"],
        [-6, FLOOR, -13, "bookshelf"],
        [-6, FLOOR + 1, -13, "bookshelf"],
        [-6, FLOOR + 2, -13, "candle[candles=2,lit=true]"],
        [6, FLOOR, -1, "spruce_stairs[facing=east]"],
        [-6, FLOOR, -1, "spruce_stairs[facing=west]"],
    ]);
}

/** A ship's wheel under the keel, lying flat, with a lantern on every second spoke. */
function hangChandelier(frame, { frame: beam }) {
    const [x, y, z] = [0, 11, -7];
    frame.fill([x, y + 1, z], [x, KEEL, z], "iron_chain[axis=y]");
    frame.set(x, y, z, `${beam}[axis=y]`);
    for (const [dx, dz] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
        frame.set(x + dx, y, z + dz, "spruce_fence");
        frame.set(x + 2 * dx, y, z + 2 * dz, "stripped_oak_log[axis=y]");
        frame.set(x + 2 * dx, y - 1, z + 2 * dz, "lantern[hanging=true]");
        frame.set(x + 2 * dx + dz, y, z + 2 * dz + dx, `spruce_slab[type=top]`);
        frame.set(x + 2 * dx - dz, y, z + 2 * dz - dx, `spruce_slab[type=top]`);
    }
    for (const side of [-5, 5]) {
        hangLantern(frame, [side, 9, -4], 0);
    }
}
