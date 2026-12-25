import { layRowingBoat } from "./rowing-boat.js";
import { DECK, SEA, pile } from "./timber.js";

const GUNWALE = SEA + 1;

/** `bow` is the direction of the local west end, `line` the length of the rope to the mooring post. */
const BOATS = [
    { x: -30, z: -24, turn: "south", half: 3, wood: "spruce", trim: "dark_oak", benches: [-1, 1], oars: 1, line: 3, load: loadFisher },
    { x: -38, z: 14, turn: "west", half: 3, wood: "oak", trim: "spruce", benches: [0], line: 2, load: loadLamp },
    { x: -24, z: 27, turn: "north", half: 3, wood: "acacia", trim: "spruce", benches: [1], oars: 0, line: 2, load: loadNets },
    { x: 14, z: -36, turn: "east", half: 4, wood: "dark_oak", trim: "spruce", benches: [2], line: 3, load: loadSail },
    { x: -46, z: -14, turn: "east", half: 3, wood: "spruce", trim: "oak", benches: [], line: 2, load: loadCanvas },
];

export function buildBoats(canvas) {
    for (const boat of BOATS) {
        const frame = canvas.facing(boat.turn, [boat.x, 0, boat.z]);
        layRowingBoat(frame, SEA, boat);
        moor(frame, boat);
        boat.load(frame);
    }
}

function moor(frame, { half, line }) {
    const post = -half - line - 1;
    frame.fill([post + 1, GUNWALE, 0], [-half - 1, GUNWALE, 0], "iron_chain[axis=x]");
    pile(frame, post, 0, DECK, "spruce_log");
    frame.set(post, DECK + 1, 0, "spruce_slab");
}

function loadFisher(frame) {
    frame.set(2, GUNWALE, 0, "barrel[facing=up]");
    frame.set(0, GUNWALE, 1, "composter[level=0]");
}

function loadLamp(frame) {
    frame.set(-1, GUNWALE, 0, "spruce_fence");
    frame.set(-1, GUNWALE + 1, 0, "lantern");
}

function loadNets(frame) {
    frame.set(-1, GUNWALE, 0, "mangrove_roots");
    frame.set(2, GUNWALE, 0, "barrel[facing=up]");
}

/** A small three-cornered sail on its boom. */
function loadSail(frame) {
    frame.fill([-1, GUNWALE, 0], [-1, GUNWALE + 6, 0], "spruce_fence");
    const rows = ["white_wool", "white_wool", "orange_wool", "white_wool"];
    rows.forEach((cloth, up) => frame.fill([0, GUNWALE + 2 + up, 0], [rows.length - 1 - up, GUNWALE + 2 + up, 0], cloth));
    frame.fill([0, GUNWALE + 1, 0], [rows.length, GUNWALE + 1, 0], "spruce_fence");
}

/** Covered with sailcloth for the winter. */
function loadCanvas(frame) {
    frame.fill([-1, GUNWALE, 0], [2, GUNWALE, 0], "barrel[facing=up]");
    for (let x = -1; x <= 1; x++) {
        frame.fill([x, GUNWALE, -1], [x, GUNWALE, 1], "stripped_spruce_wood");
        frame.fill([x, GUNWALE + 1, -1], [x, GUNWALE + 1, 1], x === 0 ? "orange_carpet" : "white_carpet");
    }
}
