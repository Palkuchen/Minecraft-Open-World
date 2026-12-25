import { DECK } from "../site.js";

const PLACE = [-44, DECK, 22];
/** Half width and depth of the upright boat for every layer above the deck. */
const SHAPE = [[3, 3], [3, 3], [3, 3], [3, 3], [3, 3], [2, 3], [2, 2], [1, 2], [0, 1]];
const ROUND = 2.6;
const STRAKES = ["spruce", "spruce", "dark_oak", "spruce"];

const holds = (x, y, z) => {
    const [half, depth] = SHAPE[y - 1] ?? [-1, 0];
    return z <= 0 && half >= 0 && (Math.abs(x) / (half + 0.6)) ** ROUND + (-z / (depth + 0.6)) ** ROUND <= 1;
};
const isShell = (x, y, z) => holds(x, y, z) && [[1, 0, 0], [-1, 0, 0], [0, 0, -1], [0, 1, 0], [1, 1, 0], [-1, 1, 0], [0, 1, -1]].some(([dx, dy, dz]) => !holds(x + dx, y + dy, z + dz));

/** Where the sides lean in towards the bow, turned stairs take the step. */
function plankAt(x, y, z) {
    const wood = z === 0 ? "dark_oak" : STRAKES[Math.abs(x)];
    if (x !== 0 && !holds(x, y + 1, z) && !holds(x + Math.sign(x), y, z)) {
        return `${wood}_stairs[facing=${x > 0 ? "west" : "east"}]`;
    }
    return z === 0 ? "stripped_dark_oak_log[axis=y]" : `${wood}_planks`;
}

/** An old boat on its stern. Its bow is the roof and its hollow side is the shop. */
export function buildMapStall(canvas) {
    const frame = canvas.facing("west", PLACE);
    for (let y = 1; y <= SHAPE.length; y++) {
        for (let x = -3; x <= 3; x++) {
            for (let z = -3; z <= 0; z++) {
                if (isShell(x, y, z)) {
                    frame.set(x, y, z, plankAt(x, y, z));
                }
            }
        }
        const depth = SHAPE[y - 1][1];
        frame.set(0, y, -depth - 1, "stripped_oak_log[axis=y]");
    }
    frame.set(0, SHAPE.length + 1, -1, "stripped_oak_log[axis=y]");
    frame.set(0, SHAPE.length + 1, 0, "stripped_oak_log[axis=y]");
    frame.set(0, SHAPE.length + 2, 0, "oak_slab");
    furnish(frame);
    return [{ name: "im Kartenstand", at: frame.toWorld(0, 1, -1) }];
}

/** Sheets of birch hang on the ribs, the tables stand left and right of the way in. */
function furnish(frame) {
    frame.fill([-2, 6, -1], [2, 6, -1], "stripped_dark_oak_log[axis=x]");
    frame.set(0, 5, -1, "lantern[hanging=true]");
    frame.set(-2, 1, 0, "cartography_table");
    frame.set(-2, 1, 1, "spruce_planks");
    frame.set(-2, 2, 1, "white_carpet");
    frame.set(-3, 1, 1, "barrel[facing=up]");
    frame.set(-3, 2, 1, "candle[candles=2,lit=true]");
    frame.set(2, 1, 0, "bookshelf");
    frame.set(2, 2, 0, "potted_fern");
    frame.set(2, 1, 1, "lectern[facing=south]");
    frame.set(-2, 1, -1, "bookshelf");
    frame.set(-2, 2, -1, "bookshelf");
    frame.set(2, 1, -1, "barrel[facing=up]");
    frame.set(2, 2, -1, "flower_pot");
    for (const x of [-1, 0, 1]) {
        for (const y of [2, 3]) {
            if (!(x === 0 && y === 3)) {
                frame.set(x, y, -2, `${y === 2 ? "birch" : "pale_oak"}_trapdoor[facing=south,open=true]`);
            }
        }
    }
}
