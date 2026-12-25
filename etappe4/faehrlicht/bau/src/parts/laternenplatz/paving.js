import { CENTER, GROUND } from "./site.js";

const AREA = { west: -149, east: -118, north: -20, south: 20 };
const RINGS = [6, 11, 12];
const STAR_REACH = 5;
const BEACON = "waxed_copper_bulb[lit=true]";
const NEIGHBOURS = [[1, 0], [-1, 0], [0, 1], [0, -1]];
const DECK = { east: -137, halfWidth: 4 };

export function layPaving(canvas) {
    const isPlaza = (x, z) => canvas.allows(x, GROUND, z) && canvas.isAir(x, GROUND + 1, z);
    const tiles = [];
    for (let x = AREA.west; x <= AREA.east; x++) {
        for (let z = AREA.north; z <= AREA.south; z++) {
            if (isPlaza(x, z)) {
                const isEdge = NEIGHBOURS.some(([dx, dz]) => !isPlaza(x + dx, z + dz));
                tiles.push([x, z, isEdge ? "tuff_bricks" : toneAt(x - CENTER.x, z - CENTER.z)]);
            }
        }
    }
    tiles.forEach(([x, z, tone]) => canvas.set(x, GROUND, z, tone));
}

function toneAt(dx, dz) {
    const radius = Math.round(Math.hypot(dx, dz));
    const onRay = dx === 0 || dz === 0 || Math.abs(dx) === Math.abs(dz);
    if (RINGS.includes(radius)) {
        return onRay && radius < RINGS[2] ? BEACON : "mud_bricks";
    }
    if (radius < RINGS[0]) {
        return starAt(Math.abs(dx), Math.abs(dz));
    }
    if (dx + CENTER.x <= DECK.east && Math.abs(dz) <= DECK.halfWidth) {
        return deckRib(dz);
    }
    if (onRay) {
        return radius < RINGS[1] ? "mud_bricks" : "tuff_bricks";
    }
    if (radius < RINGS[1]) {
        return radius % 2 === 0 ? "polished_andesite" : "stone_bricks";
    }
    return radius % 3 === 0 ? "polished_andesite" : "stone_bricks";
}

/** A compass rose: long points along the axes, short ones between them. */
function starAt(dx, dz) {
    const [long, short] = [Math.max(dx, dz), Math.min(dx, dz)];
    if (long === 0) {
        return "chiseled_tuff_bricks";
    }
    if (long + short * 3 <= STAR_REACH) {
        return "smooth_sandstone";
    }
    return long === short && long <= 3 ? "mud_bricks" : "polished_tuff";
}

/** Dark ribs like the seams of a deck lead to the gate. */
function deckRib(dz) {
    return dz % 2 === 0 ? "mud_bricks" : "polished_andesite";
}
