import { FERRY, PIER } from "../../../../entwurf/src/plan.js";
import { buildCabin, inCastle } from "./ferry-cabin.js";
import { raiseMast } from "./ferry-sail.js";
import { layPlanks, shipLines } from "./ship-hull.js";
import { DECK, SEABED } from "./timber.js";

const BOW = FERRY.x - FERRY.halfLength;
const STERN = FERRY.x + FERRY.halfLength;
const KEEL = 58;
const GATE = 1;
const WOODS = { 59: "dark_oak", 60: "dark_oak", 61: "dark_oak", 62: "spruce", 63: "spruce" };
const COURSES = {
    59: { half: 2, rake: 4, tuck: 2 },
    60: { half: 3, rake: 3, tuck: 1 },
    61: { half: 4, rake: 2, tuck: 1 },
    62: { half: 4.6, rake: 1 },
    63: { half: 5, rake: 0 },
    64: { half: 5, rake: 0 },
};
const LAMPS = [2, 9];

/** The ship on which every new character wakes up. Its bow is open towards the pier. */
export function buildFerry(canvas) {
    const lines = shipLines({ middle: FERRY.x, bow: BOW, stern: STERN, courses: COURSES });
    layPlanks(canvas, lines, { bottom: KEEL + 1, deck: DECK - 1, wood: (y) => WOODS[y] });
    canvas.fill([BOW + 4, KEEL, 0], [STERN - 2, KEEL, 0], "stripped_dark_oak_log[axis=x]");
    layDeck(canvas, lines);
    raiseBulwark(canvas, lines);
    layGangway(canvas);
    furnishDeck(canvas);
    raiseMast(canvas);
    return [
        { name: "Fährdeck", at: [FERRY.x, DECK + 1, FERRY.z] },
        ...buildCabin(canvas, lines),
    ];
}

function layDeck(canvas, lines) {
    for (let x = BOW; x <= STERN; x++) {
        for (let z = -FERRY.halfWidth; z <= FERRY.halfWidth; z++) {
            if (!lines.holds(x, DECK, z)) {
                continue;
            }
            const inner = z % 3 === 0 ? "stripped_oak_log[axis=x]" : "oak_planks";
            canvas.set(x, DECK, z, lines.isEdge(x, DECK, z) ? `stripped_dark_oak_log[axis=${Math.abs(z) > 2 ? "x" : "z"}]` : inner);
        }
    }
}

function raiseBulwark(canvas, lines) {
    for (let x = BOW; x <= STERN; x++) {
        for (let z = -FERRY.halfWidth; z <= FERRY.halfWidth; z++) {
            const isGate = x < BOW + 2 && Math.abs(z) <= GATE;
            if (!lines.isEdge(x, DECK, z) || inCastle(lines, x, z) || isGate) {
                continue;
            }
            canvas.set(x, DECK + 1, z, "acacia_planks");
            const high = x < BOW + 4;
            canvas.set(x, DECK + 2, z, high ? "acacia_planks" : "dark_oak_slab");
            if (high) {
                canvas.set(x, DECK + 3, z, "dark_oak_slab");
            }
        }
    }
    for (const side of [-1, 1]) {
        canvas.fill([BOW, DECK + 1, side * 2], [BOW, DECK + 3, side * 2], "stripped_dark_oak_log[axis=y]");
        canvas.set(BOW, DECK + 4, side * 2, "lantern");
        for (const x of LAMPS) {
            canvas.set(x, DECK + 2, side * FERRY.halfWidth, "stripped_dark_oak_log[axis=y]");
            canvas.set(x, DECK + 3, side * FERRY.halfWidth, "dark_oak_fence");
            canvas.set(x, DECK + 4, side * FERRY.halfWidth, "lantern");
        }
    }
}

function layGangway(canvas) {
    for (let x = PIER.to + 1; x < BOW; x++) {
        canvas.fill([x, DECK, -GATE], [x, DECK, GATE], "spruce_slab[type=top]");
    }
    canvas.fill([BOW + 1, SEABED + 1, -8], [BOW + 1, DECK + 1, -8], "spruce_log[axis=y]");
    canvas.fill([BOW + 1, SEABED + 1, 8], [BOW + 1, DECK + 1, 8], "spruce_log[axis=y]");
    for (const side of [-1, 1]) {
        canvas.fill([BOW + 1, DECK + 1, side * 7], [BOW + 1, DECK + 1, side * 4], "iron_chain[axis=z]");
    }
}

function furnishDeck(canvas) {
    for (const [side, back] of [[-1, "north"], [1, "south"]]) {
        canvas.fill([4, DECK + 1, side * 4], [7, DECK + 1, side * 4], `spruce_stairs[facing=${back}]`);
        canvas.set(3, DECK + 1, side * 4, "dark_oak_trapdoor[facing=west,open=true]");
        canvas.set(8, DECK + 1, side * 4, "dark_oak_trapdoor[facing=east,open=true]");
    }
    canvas.set(-2, DECK + 1, 3, "barrel[facing=up]");
    canvas.set(-1, DECK + 1, 3, "barrel[facing=north]");
    canvas.set(-1, DECK + 1, 4, "barrel[facing=up]");
    canvas.set(-1, DECK + 2, 4, "potted_fern");
    canvas.set(-2, DECK + 1, -3, "composter[level=0]");
    canvas.set(-1, DECK + 1, -4, "stripped_oak_wood");
    canvas.set(-1, DECK + 2, -4, "light_blue_carpet");
}
