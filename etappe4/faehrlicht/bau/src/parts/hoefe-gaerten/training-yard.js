import { clear, eachColumn, site } from "./ground.js";
import { buildDummies } from "./straw-dummies.js";
import { buildWeaponRack } from "./weapon-rack.js";

const YARD = site("uebungshof");
const RIM = 12.4;
const LINES = [3, 7];
const EDGE = 10.6;
const RAIL_SPACING = 5;
/** West of this line the town wall stands close, so the piers carry lanterns. */
const SHADE = -8;
/** Directions of the ways in, as unit vectors, with half their width. */
const ENTRIES = [
    { dx: 0.83, dz: -0.56, half: 3.6 },
    { dx: 0.64, dz: 0.77, half: 2.8 },
    { dx: -0.68, dz: -0.73, half: 2.6 },
];

export function buildTrainingYard(canvas) {
    clear(canvas, YARD, RIM);
    layFloor(canvas);
    buildRail(canvas);
    buildDummies(canvas, YARD);
    buildWeaponRack(canvas, [YARD.x, YARD.ground, YARD.z - 11]);
    buildStand(canvas);
    const feet = YARD.ground + 1;
    return [
        { name: "training yard, middle", at: [YARD.x, feet, YARD.z] },
        { name: "training yard, way in from the street", at: [YARD.x + 9, feet, YARD.z - 6] },
        { name: "training yard, south way in", at: [YARD.x + 8, feet, YARD.z + 9] },
        { name: "training yard, north way in", at: [YARD.x - 8, feet, YARD.z - 8] },
        { name: "training yard, weapon rack", at: [YARD.x, feet, YARD.z - 8] },
        { name: "training yard, trainer", at: [YARD.x + 7, feet, YARD.z - 5] },
    ];
}

function entryAt(dx, dz) {
    return ENTRIES.find((entry) => dx * entry.dx + dz * entry.dz > 0 && Math.abs(dx * entry.dz - dz * entry.dx) <= entry.half);
}

function layFloor(canvas) {
    eachColumn(YARD, RIM, ({ x, z, dx, dz, distance }) => canvas.set(x, YARD.ground, z, floorAt(dx, dz, distance)));
}

/** Trodden earth with two rings of pale stone. Short marks on the outer ring show the distances. */
function floorAt(dx, dz, distance) {
    const radius = Math.round(distance);
    const isMark = (dx === 0 || dz === 0) && radius > LINES[1] && radius < LINES[1] + 3;
    if (radius === 0 || ((dx === 0 || dz === 0) && radius === LINES[1])) {
        return "waxed_copper_bulb[lit=true]";
    }
    if (LINES.includes(radius) || isMark) {
        return "smooth_sandstone";
    }
    if (radius < LINES[0]) {
        return "smooth_sandstone";
    }
    if (distance > EDGE) {
        return entryAt(dx, dz) ? "mud_bricks" : "tuff_bricks";
    }
    return "packed_mud";
}

/** A fence between stone piers. Every pier beside a way in carries a light. */
function buildRail(canvas) {
    const rim = [];
    eachColumn(YARD, RIM, ({ x, z, dx, dz }) => {
        const isRim = [-1, 0, 1].some((ox) => [-1, 0, 1].some((oz) => Math.hypot(dx + ox, dz + oz) > RIM));
        if (isRim && !entryAt(dx, dz)) {
            rim.push({ x, z, dx, dz, turn: Math.atan2(dz, dx) });
        }
    });
    rim.sort((a, b) => a.turn - b.turn);
    let sinceEntry = 0;
    rim.forEach((cell, index) => {
        const isEnd = [rim.at(index - 1), rim[(index + 1) % rim.length]].some((other) => Math.hypot(other.x - cell.x, other.z - cell.z) > 2);
        sinceEntry = isEnd ? 0 : sinceEntry + 1;
        buildRailCell(canvas, cell, isEnd, sinceEntry % RAIL_SPACING === 0);
    });
}

function buildRailCell(canvas, { x, z, dx }, isEnd, isPier) {
    const { ground } = YARD;
    if (isEnd) {
        canvas.fill([x, ground + 1, z], [x, ground + 2, z], "tuff_bricks");
        canvas.set(x, ground + 3, z, "polished_tuff_wall");
        canvas.set(x, ground + 4, z, "lantern");
        return;
    }
    canvas.set(x, ground + 1, z, isPier ? "polished_tuff" : "spruce_fence");
    canvas.set(x, ground + 2, z, isPier ? (dx < SHADE ? "lantern" : "polished_tuff_slab") : "air");
}

/** Two rows of seats in the south, the upper one on a wooden step. */
function buildStand(canvas) {
    const { x, z, ground } = YARD;
    const half = 3;
    canvas.fill([x - half, ground + 1, z + 9], [x + half, ground + 1, z + 9], "spruce_stairs[facing=south]");
    canvas.fill([x - half, ground + 1, z + 10], [x + half, ground + 1, z + 10], "stripped_spruce_log[axis=x]");
    canvas.fill([x - half, ground + 2, z + 10], [x + half, ground + 2, z + 10], "spruce_stairs[facing=south]");
    for (const side of [-1, 1]) {
        const end = x + side * (half + 1);
        canvas.set(end, ground + 1, z + 9, "dark_oak_slab");
        canvas.set(end, ground + 1, z + 10, "dark_oak_planks");
        canvas.fill([end, ground + 2, z + 10], [end, ground + 4, z + 10], "dark_oak_fence");
        canvas.set(end, ground + 5, z + 10, "dark_oak_slab");
        canvas.set(end - side, ground + 4, z + 10, "dark_oak_fence");
        canvas.set(end - side, ground + 3, z + 10, "lantern[hanging=true]");
    }
}
