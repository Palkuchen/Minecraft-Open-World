import { isWestRoad } from "../../../../entwurf/src/coast.js";
import { hills } from "../../../../entwurf/src/noise.js";
import { SEA_LEVEL } from "../../../../entwurf/src/plan.js";
import { cairn } from "./pieces.js";
import { pickAt } from "./random.js";

const SIDES = [[1, 0], [-1, 0], [0, 1], [0, -1]];
const TREAD = ["coarse_dirt", "packed_mud", "coarse_dirt", "rooted_dirt", "gravel"];
const CLIMB = 5;
const TURN = 0.3;
const WINDING = 1.6;
const SEARCH_LIMIT = 90000;
const LIGHT_EVERY = 22;
const LINK = 28;
const KERBS_TRIED = 14;

/** Trodden ways from the town to the shore, the cliffs and the clearings. */
const TRAILS = [
    { name: "beach in the north", from: [-29, -88], to: [-20, -108] },
    { name: "northern clearing", from: [-70, -141], to: [-98, -172] },
    { name: "point in the south-east", from: [-46, 115], to: [-52, 172] },
    { name: "southern cliff", from: [-72, 144], to: [-128, 168] },
    { name: "western cliff", from: [-152, 96], to: [-224, 92] },
    { name: "north-western wood", from: [-205, -76], to: [-196, -140] },
];

export function layTrails(site, lights) {
    return TRAILS.flatMap(({ name, from, to }) => {
        const way = wayFromStreet(site, from, to) ?? findWay(site, from, to);
        if (!way) {
            return [];
        }
        tread(site, way);
        setLights(site, lights, way);
        const [x, z] = way.at(-1);
        return [{ name, at: [x, site.ground(x, z) + 1, z] }];
    });
}

/** A path from the front of a small place to the nearest street. */
export function linkToStreet(site, front) {
    site.paths.add(keyOf(...front));
    const way = wayFromStreet(site, front, front);
    if (way) {
        tread(site, way);
    }
}

/** Tries the kerbs around a point, the nearest first. */
function wayFromStreet(site, [x, z], goal) {
    const kerbs = [];
    for (let dx = -LINK; dx <= LINK; dx++) {
        for (let dz = -LINK; dz <= LINK; dz++) {
            const [cellX, cellZ] = [x + dx, z + dz];
            const isKerb = SIDES.some(([sideX, sideZ]) => site.isRoad(cellX + sideX, cellZ + sideZ) && site.ground(cellX + sideX, cellZ + sideZ) === site.ground(cellX, cellZ));
            if (isKerb && isPassable(site, cellX, cellZ)) {
                kerbs.push({ away: Math.hypot(dx, dz), place: [cellX, cellZ] });
            }
        }
    }
    kerbs.sort((a, b) => a.away - b.away);
    for (let next = 0; next < kerbs.length; next += Math.ceil(kerbs.length / KERBS_TRIED)) {
        const way = findWay(site, kerbs[next].place, goal);
        if (way) {
            return way;
        }
    }
    return null;
}

const keyOf = (x, z) => `${x},${z}`;

/** Free to walk on, also between the houses. */
function isPassable(site, x, z) {
    if (site.paths.has(keyOf(x, z))) {
        return true;
    }
    const ground = site.ground(x, z);
    const isFree = [1, 2].every((up) => site.canvas.get(x, ground + up, z).boxes.length === 0);
    return isFree && !site.isTaken(x, z) && !site.isRoad(x, z) && ground > SEA_LEVEL && site.canvas.get(x, ground, z).full;
}

/** The gentlest way. It never climbs on two blocks in a row, so half steps are enough. */
function findWay(site, from, to) {
    const start = nearestOpen(site, from);
    const goal = nearestOpen(site, to);
    if (!start || !goal) {
        return null;
    }
    const nodes = new Map([[keyOf(...start), { place: start, cost: 0, before: null }]]);
    const buckets = new Map([[0, [start]]]);
    let done = 0;
    for (let level = 0; level < 4000 && done < SEARCH_LIMIT; level++) {
        for (const place of buckets.get(level) ?? []) {
            const node = nodes.get(keyOf(...place));
            if (node.closed) {
                continue;
            }
            node.closed = true;
            done++;
            if (place[0] === goal[0] && place[1] === goal[1]) {
                return trace(nodes, node);
            }
            for (const [dx, dz] of SIDES) {
                step(site, nodes, buckets, node, [place[0] + dx, place[1] + dz], goal);
            }
        }
    }
    return null;
}

function step(site, nodes, buckets, node, next, goal) {
    if (!isPassable(site, ...next)) {
        return;
    }
    const ground = site.ground(...next);
    const climb = Math.abs(ground - site.ground(...node.place));
    const before = node.before?.place;
    const isSteep = climb > 1 || (before && Math.abs(ground - site.ground(...before)) > 1);
    if (isSteep) {
        return;
    }
    const turns = before && (next[0] - node.place[0] !== node.place[0] - before[0] || next[1] - node.place[1] !== node.place[1] - before[1]);
    const cost = node.cost + 1 + climb * CLIMB + (turns ? TURN : 0) + WINDING * (1 + hills(next[0], next[1], 9, 770));
    const known = nodes.get(keyOf(...next));
    if (known && known.cost <= cost) {
        return;
    }
    nodes.set(keyOf(...next), { place: next, cost, before: node });
    const guess = Math.floor(cost + Math.hypot(next[0] - goal[0], next[1] - goal[1]));
    if (!buckets.has(guess)) {
        buckets.set(guess, []);
    }
    buckets.get(guess).push(next);
}

function trace(nodes, last) {
    const way = [];
    for (let node = last; node; node = node.before) {
        way.push(node.place);
    }
    return way.reverse();
}

function nearestOpen(site, [x, z]) {
    let best = null;
    for (let dx = -9; dx <= 9; dx++) {
        for (let dz = -9; dz <= 9; dz++) {
            const away = Math.hypot(dx, dz);
            if ((!best || away < best.away) && isPassable(site, x + dx, z + dz)) {
                best = { away, place: [x + dx, z + dz] };
            }
        }
    }
    return best?.place;
}

function tread(site, way) {
    const cells = new Map(way.map((place) => [keyOf(...place), place]));
    for (const [x, z] of way) {
        for (const [dx, dz] of SIDES) {
            const beside = [x + dx, z + dz];
            const isLevel = isPassable(site, ...beside) && site.ground(...beside) === site.ground(x, z);
            if (isLevel && (dx + dz > 0 || pickAt([0, 0, 1], ...beside, 771))) {
                cells.set(keyOf(...beside), beside);
            }
        }
    }
    const onWay = new Set(way.map((place) => keyOf(...place)));
    for (const [key, [x, z]] of cells) {
        const ground = site.ground(x, z);
        const isRise = SIDES.some(([dx, dz]) => cells.has(keyOf(x + dx, z + dz)) && site.ground(x + dx, z + dz) === ground + 1);
        if (site.canvas.allows(x, ground, z) && site.canvas.isAir(x, ground + 1, z)) {
            site.canvas.set(x, ground, z, isRise ? "coarse_dirt" : pickAt(TREAD, x, z, 772));
        }
        if (isRise && site.canvas.isAir(x, ground + 1, z) && site.canvas.allows(x, ground + 1, z)) {
            site.canvas.set(x, ground + 1, z, onWay.has(key) ? "spruce_slab" : "mud_brick_slab");
        }
        site.paths.add(key);
        site.claim(x, z);
    }
}

function setLights(site, lights, way) {
    for (let step = LIGHT_EVERY / 2; step < way.length; step += LIGHT_EVERY) {
        const [x, z] = way[Math.floor(step)];
        const spots = [[3, 0], [-3, 0], [0, 3], [0, -3]].map(([dx, dz]) => [x + dx, z + dz]);
        spots.some(([spotX, spotZ]) => {
            const ground = site.ground(spotX, spotZ);
            const isFlat = SIDES.every(([dx, dz]) => site.ground(spotX + dx, spotZ + dz) === ground && !site.isRoad(spotX + dx, spotZ + dz));
            const draft = site.draft();
            cairn(draft, [spotX, ground, spotZ]);
            return isFlat && !isWestRoad(spotX, spotZ) && site.build(draft) && (lights.add(spotX, ground + 3, spotZ), true);
        });
    }
}
