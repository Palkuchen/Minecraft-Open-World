import { BOAT, DECK, FEET } from "./site.js";

/** The same lines as the hulls on the roofs of the town, only the right way up. */
const KEEL = DECK + 2;
const RISE = 7;
const GUNWALE = KEEL + RISE;
const HALF = { length: 8, width: 4.4, inner: 3.4 };
const BULGE = 2.4;
/** Room in front of the last plank and roundness: the bow is sharp, the stern stays wide. */
const BOW = { room: 0.6, taper: 2.2 };
const STERN = { room: 1.2, taper: 5 };
const STEM_LEAN = 2;
const RIBS = [-6, -3, 0, 3, 6];
const BLOCKS = [-7, -3, 1, 5];
/** How far east the planks reach already, for every course above the keel. */
const PLANKED = { north: [9, 9, 9, 9, 6, 3, 0], south: [9, 9, 6, 3, 0, -3, -3] };
const SIDES = [[-1, 0], [1, 0], [0, -1], [0, 1], [-1, -1], [-1, 1], [1, -1], [1, 1]];

const lengthAt = (up) => HALF.length - Math.floor(STEM_LEAN * partAt(up) ** 2);
const partAt = (up) => (RISE - up) / (RISE + 0.6);

function holds(half, x, up, z) {
    const length = lengthAt(up);
    if (up < 1 || Math.abs(x) > length) {
        return false;
    }
    const width = half * Math.sqrt(1 - partAt(up) ** BULGE);
    const { room, taper } = x < 0 ? BOW : STERN;
    return Math.abs(z) <= Math.floor(width * (1 - (Math.abs(x) / (length + room)) ** taper) ** 0.6 + 0.35);
}

const isSkin = (half, x, up, z) => holds(half, x, up, z) && SIDES.some(([dx, dz]) => !holds(half, x + dx, up - 1, z + dz));

/** A boat in the making: planked at the bow, bare ribs at the stern. */
export function buildHull(canvas) {
    const frame = canvas.facing("south", [BOAT.x, KEEL, BOAT.z]);
    setRibs(frame);
    layPlanks(frame);
    layKeel(frame);
    setShores(frame);
    fitInside(frame);
    return [
        { name: "Boot im Bau, Nordseite", at: [BOAT.x + 2, FEET, BOAT.z - 6] },
        { name: "Boot im Bau, Heck", at: [BOAT.x + 11, FEET, BOAT.z] },
    ];
}

function setRibs(frame) {
    for (const x of RIBS) {
        for (let up = 1; up <= RISE; up++) {
            for (let z = -4; z <= 4; z++) {
                if (isSkin(HALF.inner, x, up, z)) {
                    const isSteep = !holds(HALF.inner, x, up, z + Math.sign(z)) && up > 2;
                    frame.set(x, up, z, `stripped_spruce_log[axis=${isSteep ? "y" : "z"}]`);
                }
            }
        }
        for (const side of [-1, 1]) {
            const z = [4, 3, 2, 1].find((width) => holds(HALF.inner, x, RISE, width));
            frame.set(x, RISE + 1, side * z, "stripped_spruce_log[axis=y]");
        }
    }
}

function layPlanks(frame) {
    for (let up = 1; up <= RISE; up++) {
        const wood = up % 3 === 0 ? "spruce" : "acacia";
        for (let x = -HALF.length; x <= HALF.length; x++) {
            for (let z = -4; z <= 4; z++) {
                const reach = PLANKED[z < 0 ? "north" : "south"][up - 1];
                if (!isSkin(HALF.width, x, up, z)) {
                    continue;
                }
                if (x <= reach) {
                    frame.set(x, up, z, plankAt(x, up, z, wood));
                } else if (up === RISE && x === HALF.length) {
                    frame.set(x, up, z, "stripped_oak_log[axis=z]");
                } else if (up === RISE && !holds(HALF.width, x, up, z + Math.sign(z))) {
                    frame.set(x, up, z, "stripped_oak_log[axis=x]");
                }
            }
        }
    }
}

/** An edge without a plank below is a turned stair, so the side curves in. */
function plankAt(x, up, z, wood) {
    if (holds(HALF.width, x, up - 1, z)) {
        return `${wood}_planks`;
    }
    if (z !== 0 && !holds(HALF.width, x, up, z + Math.sign(z))) {
        return `${wood}_stairs[facing=${z > 0 ? "north" : "south"},half=top]`;
    }
    if (x !== 0 && !holds(HALF.width, x + Math.sign(x), up, z)) {
        return `${wood}_stairs[facing=${x > 0 ? "west" : "east"},half=top]`;
    }
    return `${wood}_planks`;
}

function layKeel(frame) {
    const foot = lengthAt(0) + 1;
    for (let x = -foot; x <= foot; x++) {
        frame.set(x, 0, 0, "stripped_oak_log[axis=x]");
    }
    for (const side of [-1, 1]) {
        for (let up = 1; up <= RISE; up++) {
            frame.set(side * (lengthAt(up) + 1), up, 0, "stripped_oak_log[axis=y]");
            if (lengthAt(up) !== lengthAt(up - 1)) {
                frame.set(side * lengthAt(up), up, 0, "stripped_oak_log[axis=y]");
            }
        }
        frame.set(side * (HALF.length + 1), RISE + 1, 0, "stripped_oak_log[axis=y]");
    }
    frame.set(-HALF.length - 1, RISE + 2, 0, "stripped_oak_log[axis=y]");
    frame.set(-HALF.length - 2, RISE + 2, 0, "spruce_stairs[facing=east,half=top]");
    BLOCKS.forEach((x) => frame.fill([x, -1, -1], [x, -1, 1], "dark_oak_log[axis=z]"));
}

/** Props under the turn of the bilge keep the boat upright. */
function setShores(frame) {
    for (const x of [-5, -1, 3]) {
        for (const z of [-3, 3]) {
            for (let up = -1; up < RISE && frame.isAir(x, up, z); up++) {
                frame.set(x, up, z, "spruce_fence");
            }
        }
    }
}

function fitInside(frame) {
    for (const x of [-6, -3]) {
        frame.fill([x, 5, -2], [x, 5, 2], "stripped_spruce_log[axis=z]");
    }
    frame.fill([-6, 6, -1], [-3, 6, 1], "spruce_slab");
    frame.set(-3, 4, 0, "lantern[hanging=true]");
    frame.set(1, 2, 0, "barrel[facing=up]");
}
