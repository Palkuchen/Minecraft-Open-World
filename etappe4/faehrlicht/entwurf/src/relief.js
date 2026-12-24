import { AREAS, HOUSES, LEVELS, SQUARE, STAIRS, STREET_HALF_WIDTH, stairSpan, toPolar } from "./plan.js";
import { footprint, layOutHomes } from "./houses.js";
import { chance, hills, smoothstep } from "./noise.js";

const DEGREES = 180 / Math.PI;
const TURN = 0.25;
const BULGE = 4.5;
const CLEARANCE = 8;
const CALM = 14;
const ROCKY_FROM = 0.45;
const BANK = { depth: 4, height: 3 };
const GARDEN = { fromHouse: 3, fromStreet: 3, height: 2.4 };

const boxes = [...HOUSES, ...layOutHomes()].map((house) => ({ ...footprint(house), level: house.level }));
const slots = (reach) => Math.ceil((2 * reach) / TURN) + 1;

/** For every angle: 0 where the wall must keep its line, 1 where it may wander. */
function freedom(upper) {
    const { inner, reach } = LEVELS[upper];
    const free = new Float32Array(slots(reach)).fill(1);
    const block = (x, z) => {
        const { radius, angle } = toPolar(x, z);
        if (radius < inner - CLEARANCE - 1 || radius > inner + 2) {
            return;
        }
        const margin = (3 / inner) * DEGREES;
        const [from, to] = [angle - margin, angle + margin].map((edge) => Math.round((edge + reach) / TURN));
        free.fill(0, Math.max(0, from), Math.max(0, to + 1));
    };
    boxes.forEach((box) => eachCell(box, block));
    STAIRS.filter((stair) => stair.lower + 1 === upper).forEach((stair) => {
        const { west, east } = stairSpan(stair);
        eachCell({ west, east, north: stair.z - stair.halfWidth - 2, south: stair.z + stair.halfWidth + 2 }, block);
    });
    AREAS.forEach(({ x, z, radius }) => eachCell({ west: x - radius, east: x + radius, north: z - radius, south: z + radius }, (cellX, cellZ) => {
        if (Math.hypot(cellX - x, cellZ - z) <= radius + 1) {
            block(cellX, cellZ);
        }
    }));
    if (upper >= 2) {
        eachCell({ west: -inner - 2, east: -inner + CLEARANCE, north: -SQUARE.halfWidth, south: SQUARE.halfWidth }, block);
    }
    return free.map((_, slot) => {
        let nearest = CALM;
        for (let step = -CALM; step <= CALM; step++) {
            const other = slot + step;
            if (other < 0 || other >= free.length || free[other] === 0) {
                nearest = Math.min(nearest, Math.abs(step));
            }
        }
        return smoothstep(nearest, 0, CALM);
    });
}

function eachCell({ west, east, north, south }, visit) {
    for (let x = Math.floor(west); x <= Math.ceil(east); x++) {
        for (let z = Math.floor(north); z <= Math.ceil(south); z++) {
            visit(x, z);
        }
    }
}

const freedoms = LEVELS.map((_, index) => (index === 0 ? null : freedom(index)));

function wander(upper, angle) {
    if (upper === 0) {
        return 0;
    }
    const { inner, reach } = LEVELS[upper];
    const slot = Math.round((angle + reach) / TURN);
    const along = (angle / DEGREES) * inner;
    return (freedoms[upper][slot] ?? 0) * smoothstep(hills(along, upper * 57, 19, 17), -0.5, 0.6);
}

/** Radius at which the wall below a level stands. */
export function wallRadius(upper, angle) {
    return LEVELS[upper].inner - BULGE * wander(upper, angle);
}

/** Where the wall wanders far, it is grown rock instead of masonry. */
export function isRocky(upper, angle) {
    return wander(upper, angle) > ROCKY_FROM;
}

export function levelAt(x, z) {
    const { radius, angle } = toPolar(x, z);
    return LEVELS.findLastIndex((level, index) => radius < level.outer && Math.abs(angle) <= level.reach && radius >= wallRadius(index, angle));
}

export function isStreet(x, z, margin = 0) {
    const level = LEVELS[levelAt(x, z)];
    if (!level) {
        return false;
    }
    const { radius } = toPolar(x, z);
    const onSquare = level.id === "mittelstadt" && Math.abs(z) <= SQUARE.halfWidth + margin;
    const onAxis = Math.abs(z) <= 4 + margin && radius < 160;
    const onStairway = STAIRS.some((stair) => {
        const reachesUpper = level === LEVELS[stair.lower + 1] && radius < level.street;
        const reachesLower = level === LEVELS[stair.lower] && radius > level.street;
        return Math.abs(z - stair.z) <= stair.halfWidth + margin && (reachesUpper || reachesLower);
    });
    return onSquare || onAxis || onStairway || Math.abs(radius - level.street) <= STREET_HALF_WIDTH + margin;
}

/** Banks of earth and rock lean on the walls, gardens rise gently. Streets and houses stay level. */
export function reliefAt(x, z, index) {
    const { radius, angle } = toPolar(x, z);
    const upper = index + 1;
    const gap = GARDEN.fromStreet;
    if (isStreet(x, z, 1)) {
        return 0;
    }
    const wall = LEVELS[upper] && Math.abs(angle) <= LEVELS[upper].reach ? wallRadius(upper, angle) - radius : Infinity;
    const bank = wall < BANK.depth ? BANK.height * wander(upper, angle) * (1 - wall / (BANK.depth + 1)) : 0;
    return Math.round(Math.max(bank, index > 0 && !isStreet(x, z, gap) ? garden(x, z, radius, angle, index) : 0));
}

function garden(x, z, radius, angle, index) {
    const { reach } = LEVELS[index];
    const place = [...boxes.filter((box) => box.level === index).map((box) => Math.max(box.west - x, x - box.east, box.north - z, z - box.south)), ...AREAS.filter((area) => area.level === index).map((area) => Math.hypot(x - area.x, z - area.z) - area.radius)];
    const fromPlaces = Math.min(...place) - GARDEN.fromHouse;
    const fromEdge = Math.min(radius - wallRadius(index, angle) - 3, ((reach - Math.abs(angle)) * radius) / DEGREES);
    const room = smoothstep(Math.min(fromPlaces, fromEdge), 0, 5);
    return GARDEN.height * room * smoothstep(hills(x, z, 13, 18), -0.2, 0.7);
}

/** One of `count` neighbouring tones in small patches, with a few single stones between them. */
export function patch(x, y, z, seed, count) {
    const tone = (hills(x + y * 3, z - y * 2, 6, seed) + 1) / 2 + (chance(x + y * 31, z, seed + 1) - 0.5) * 0.45;
    return Math.min(count - 1, Math.max(0, Math.floor(tone * count)));
}

