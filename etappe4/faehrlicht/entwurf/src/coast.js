import { hills, lerp, smoothstep } from "./noise.js";
import { HARBOUR_COAST, HILL, ISLAND, LEVELS, NECK, SEA_STACKS, WEST_GATE, toPolar } from "./plan.js";

const SEABED = 50;
const COAST_WOBBLE = 11;
const ROUNDING = 14;
const CLIFF = { from: -2, to: 4 };
const BEACH = { from: -8, to: 17 };
const LEDGE_DEPTH = 3;
const LEDGE_HEIGHT = 5;
const ROAD_BANK = 14;
const ROAD_HALF_WIDTH = 2.5;
const LOOKOUT_RADIUS = 5;
const NECK_START = ISLAND.x - ISLAND.halfLength + 30;

function joinSoftly(a, b, rounding) {
    const part = Math.max(0, rounding - Math.abs(a - b)) / rounding;
    return Math.max(a, b) + (part * part * rounding) / 4;
}

const cutSoftly = (a, b, rounding) => -joinSoftly(-a, -b, rounding);

/** Blocks from the shore line, negative in the sea. The harbour bay is cut out of a rounded island. */
export function inlandAt(x, z) {
    const wobble = COAST_WOBBLE * hills(x, z, 38, 3) + 4 * hills(x, z, 13, 5);
    const reach = Math.hypot((x - ISLAND.x) / ISLAND.halfLength, z / ISLAND.halfWidth);
    const island = (1 - reach) * ISLAND.halfLength + wobble;
    const harbourSide = HARBOUR_COAST.x - x - Math.max(0, Math.abs(z) - HARBOUR_COAST.straight) * HARBOUR_COAST.bend + wobble;
    const alongNeck = Math.max(NECK.west + NECK.halfWidth, Math.min(NECK_START, x));
    const neck = NECK.halfWidth - Math.hypot(x - alongNeck, z - NECK.z) + wobble * 0.7;
    const land = joinSoftly(cutSoftly(island, harbourSide, ROUNDING), neck, ROUNDING);
    return Math.min(land, toPolar(x, z).radius - LEVELS[0].inner);
}

export function roadCenter(x) {
    return x > WEST_GATE.x ? WEST_GATE.z : WEST_GATE.z + NECK.roadBend * Math.sin((WEST_GATE.x - x) / 22);
}

/** The road sinks evenly to the height at which the landscape takes over. */
export function roadHeight(x) {
    const gate = LEVELS[WEST_GATE.level].ground;
    return lerp(gate, NECK.ground, smoothstep(WEST_GATE.x - x, 8, WEST_GATE.x - NECK.seam - 8));
}

export function isWestRoad(x, z) {
    if (Math.hypot(x - NECK.lookout, z - roadCenter(NECK.lookout)) <= LOOKOUT_RADIUS) {
        return true;
    }
    const inReach = x <= WEST_GATE.x + 24 && x >= NECK.lookout;
    return inReach && Math.abs(z - roadCenter(x)) <= ROAD_HALF_WIDTH + 0.7 * hills(x, z, 6, 12);
}

export function naturalHeight(x, z) {
    const { radius } = toPolar(x, z);
    const inland = inlandAt(x, z);
    const plateau = 67 + 17 * smoothstep(radius, 90, 215) + 6 * hills(x, z, 46, 1) + 2 * hills(x, z, 17, 2);
    const beach = Math.max(1 - smoothstep(-x, 40, 70), smoothstep(hills(x, z, 58, 14), 0.3, 0.5));
    const ledge = LEDGE_DEPTH * Math.max(0, hills(x, z, 11, 15));
    const cliff = smoothstep(inland - ledge, CLIFF.from, CLIFF.to);
    const stepped = cliff > 0 && cliff < 1 ? steppedCliff(x, z, cliff, plateau - SEABED) : cliff;
    const land = lerp(SEABED, plateau, lerp(stepped, smoothstep(inland, BEACH.from, BEACH.to), beach));
    return Math.max(alongRoad(x, z, land, inland), stackHeight(x, z));
}

/** Ledges climb and sink along the shore, so no line runs level around the island. */
function steppedCliff(x, z, part, rise) {
    const shift = 4 * hills(x, z, 24, 19);
    const height = Math.round((part * rise + shift) / LEDGE_HEIGHT) * LEDGE_HEIGHT - shift;
    return Math.min(1, Math.max(0, height / rise));
}

function alongRoad(x, z, land, inland) {
    if (x > WEST_GATE.x || x < NECK.lookout - LOOKOUT_RADIUS || inland < CLIFF.to) {
        return land;
    }
    const aside = Math.abs(z - roadCenter(x));
    return lerp(roadHeight(x), land, smoothstep(aside, ROAD_HALF_WIDTH + 2, ROAD_BANK));
}

function stackHeight(x, z) {
    const heights = SEA_STACKS.map((stack) => {
        const distance = Math.hypot(x - stack.x, z - stack.z) + 1.5 * hills(x, z, 5, 16);
        return distance > stack.radius ? 0 : stack.top - 2 * Math.floor((3 * distance) / stack.radius);
    });
    return Math.max(...heights);
}

export function onHill(x, z) {
    return Math.hypot(x - HILL.x, z - HILL.z) <= HILL.radius;
}
