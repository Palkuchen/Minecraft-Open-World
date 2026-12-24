import { bench, put, smallTable, terraceTable } from "./pieces.js";

const STREET_EDGE = 94.6;
const NORTH_END = 15;
const DEPTH = 3;

const isFree = (frame, x, z) => {
    const [worldX, , worldZ] = frame.toWorld(x, 0, z);
    return Math.hypot(worldX, worldZ) >= STREET_EDGE;
};

/** Boards follow the curve of the street: wide in the north, narrow in the south. */
export function buildTerrace(frame, { wood }) {
    for (let x = 4; x <= NORTH_END; x++) {
        for (let z = 1; z <= DEPTH; z++) {
            if (isFree(frame, x, z)) {
                frame.setIfAir(x, 1, z, "spruce_trapdoor[facing=south,half=bottom]");
            }
        }
    }
    furnishNorth(frame, wood);
    furnishSouth(frame, wood);
    return [{ name: "terrace", at: [7, 1, 2] }, { name: "terrace, south bench", at: [-6, 1, 1] }, { name: "terrace, north end", at: [14, 1, 2] }];
}

/** All seats look over the street to the harbour. */
function furnishNorth(frame, wood) {
    bench(frame, [8, 1, 1], [11, 1], "spruce", "north");
    terraceTable(frame, [8, 1, 2], 11, wood);
    put(frame, [
        [9, 2, 2, "candle[candles=3,lit=true]"],
        [11, 2, 2, "potted_oxeye_daisy"],
        [12, 1, 1, "barrel[facing=up]"],
        [12, 2, 1, "potted_flowering_azalea_bush"],
        [5, 1, 1, "spruce_stairs[facing=north]"],
    ]);
    smallTable(frame, [6, 1, 1], wood);
    frame.set(7, 1, 1, "spruce_stairs[facing=north]");
    lampPost(frame, 15, 3, wood);
    lampPost(frame, 5, 3, wood);
}

function furnishSouth(frame, wood) {
    bench(frame, [-9, 1, 1], [-7, 1], "spruce", "north");
    put(frame, [
        [-10, 1, 1, "barrel[facing=up]"],
        [-10, 2, 1, "potted_cornflower"],
        [-5, 1, 1, "barrel[facing=up]"],
        [-5, 2, 1, "lantern"],
        [-11, 1, 1, "barrel[facing=east]"],
    ]);
}

function lampPost(frame, x, z, wood) {
    frame.fill([x, 1, z], [x, 3, z], `${wood}_fence`);
    frame.set(x, 4, z, "lantern");
}
