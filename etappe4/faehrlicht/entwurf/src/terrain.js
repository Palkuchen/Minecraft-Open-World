import { naturalHeight, onHill } from "./coast.js";
import { M } from "./materials.js";
import { chance, lerp, smoothstep } from "./noise.js";
import { BOUNDS, HILL, LEVELS, MOLES, MOLE_HALF_WIDTH, MOLE_RADIUS, SEA_LEVEL, STAIRS, stairSpan, toPolar } from "./plan.js";
import { levelAt, patch, reliefAt } from "./relief.js";
import { surface } from "./streets.js";
import { buildWalls } from "./walls.js";

const DEGREES = 180 / Math.PI;
const BLEND = 16;
const SEABED = 50;
const SOIL_DEPTH = 3;
const HILL_SLOPE = 7;
const PLANTED = 4;
const ROCK = [M.rockDark, M.cliff, M.rock, M.cliff, M.stone];
const FLIGHT = [M.step, M.pavingLight, M.step, M.paving];

const heights = new Map();

function distanceToLevel(level, radius, angle) {
    const radial = Math.max(level.inner - radius, radius - level.outer, 0);
    const along = (Math.max(Math.abs(angle) - level.reach, 0) * radius) / DEGREES;
    return Math.hypot(radial, along);
}

function townHeight(x, z) {
    const { radius, angle } = toPolar(x, z);
    if (radius < LEVELS[0].inner) {
        return SEABED;
    }
    const near = LEVELS.map((level) => ({ level, distance: distanceToLevel(level, radius, angle) })).sort((a, b) => a.distance - b.distance)[0];
    return lerp(near.level.ground, naturalHeight(x, z), smoothstep(near.distance, 0, BLEND));
}

function measureGround(x, z) {
    if (onHill(x, z)) {
        return HILL.ground;
    }
    const index = levelAt(x, z);
    if (index >= 0) {
        return LEVELS[index].ground + reliefAt(x, z, index);
    }
    const height = townHeight(x, z);
    if (x < HILL.x) {
        const fromHill = Math.hypot(x - HILL.x, z - HILL.z);
        return Math.round(lerp(HILL.ground, height, smoothstep(fromHill, HILL.radius, HILL.radius + HILL_SLOPE * 3)));
    }
    return Math.round(height);
}

export function groundAt(x, z) {
    const key = (x - BOUNDS.west + 2) * 1024 + (z - BOUNDS.north + 2);
    if (!heights.has(key)) {
        heights.set(key, measureGround(x, z));
    }
    return heights.get(key);
}

export function buildTerrain(grid) {
    const { west, east, north, south, bottom } = grid.bounds;
    for (let z = north; z <= south; z++) {
        for (let x = west; x <= east; x++) {
            const ground = groundAt(x, z);
            const index = levelAt(x, z);
            const lowest = Math.min(...[[1, 0], [-1, 0], [0, 1], [0, -1]].map(([dx, dz]) => groundAt(x + dx, z + dz)));
            grid.fill(x, bottom, z, x, ground, z, M.cliff);
            for (let y = Math.max(bottom, lowest); y <= ground; y++) {
                grid.set(x, y, z, ROCK[patch(x, Math.floor(y / 2) * 2, z, 80, ROCK.length)]);
            }
            const steep = ground - lowest >= PLANTED;
            if (!steep || index >= 0) {
                grid.fill(x, ground - SOIL_DEPTH, z, x, ground, z, M.grass);
            }
            const relief = index >= 0 ? ground - LEVELS[index].ground : 0;
            grid.set(x, ground, z, surface(x, z, { ground, relief, steep }));
            if (ground < SEA_LEVEL) {
                grid.fill(x, ground + 1, z, x, SEA_LEVEL, z, M.water);
            }
        }
    }
    buildWalls(grid);
    STAIRS.forEach((stair) => buildStair(grid, stair));
    buildHillStair(grid);
    MOLES.forEach((mole) => buildMole(grid, mole));
}

/** The flight stands on the lower level in front of the wall, so no street is cut. */
function buildStair(grid, stair) {
    const lower = LEVELS[stair.lower];
    const upper = LEVELS[stair.lower + 1];
    const { west, east } = stairSpan(stair);
    const rise = upper.ground - lower.ground;
    for (let z = stair.z - stair.halfWidth; z <= stair.z + stair.halfWidth; z++) {
        for (let x = west; x <= east; x++) {
            const descended = Math.max(0, x - (east - rise));
            const height = upper.ground - descended;
            const worn = FLIGHT[patch(x, 0, z, 81, FLIGHT.length)];
            grid.fill(x, lower.ground, z, x, height, z, Math.abs(z - stair.z) === stair.halfWidth ? M.wallLight : worn);
            grid.fill(x, height + 1, z, x, upper.ground + 4, z, M.air);
        }
    }
    for (const side of [-1, 1]) {
        const z = stair.z + side * (stair.halfWidth + 1);
        for (let x = west + 1; x < east; x++) {
            const height = upper.ground - Math.max(0, x - (east - rise));
            grid.fill(x, lower.ground, z, x, height, z, M.wall);
            grid.set(x, height + 1, z, M.step);
        }
        grid.fill(east, lower.ground + 1, z, east, lower.ground + 2, z, M.step);
        grid.set(east, lower.ground + 3, z, M.lamp);
        grid.set(east - rise, upper.ground + 2, z, M.lamp);
    }
}

function buildHillStair(grid) {
    const upper = LEVELS[LEVELS.length - 1];
    const start = HILL.x + HILL.radius + 1;
    const rise = HILL.ground - upper.ground;
    for (let x = HILL.x + HILL.radius - 1; x <= HILL.x + HILL.radius + 1; x++) {
        for (let z = -HILL.radius; z <= HILL.radius; z++) {
            const distance = Math.hypot(x - HILL.x, z - HILL.z);
            if (distance <= HILL.radius && distance > HILL.radius - 1.5) {
                grid.fill(x, upper.ground, z, x, HILL.ground, z, M.wall);
            }
        }
    }
    for (let z = -3; z <= 3; z++) {
        for (let step = 0; step <= rise; step++) {
            const x = start - step;
            grid.fill(x, upper.ground, z, x, upper.ground + step, z, M.step);
            grid.fill(x, upper.ground + step + 1, z, x, HILL.ground + 4, z, M.air);
        }
    }
}

function buildMole(grid, mole) {
    const { west, east, north, south } = grid.bounds;
    const [from, to] = [Math.min(mole.from, mole.to), Math.max(mole.from, mole.to)];
    for (let z = north; z <= south; z++) {
        for (let x = west; x <= east; x++) {
            const { radius, angle } = toPolar(x, z);
            const offset = Math.abs(radius - MOLE_RADIUS);
            if (angle < from || angle > to || offset > MOLE_HALF_WIDTH + 2) {
                continue;
            }
            const rubble = offset > MOLE_HALF_WIDTH;
            const top = LEVELS[0].ground - (rubble ? 2 + Math.floor(chance(x, z, 4) * 2) : 0);
            grid.fill(x, SEABED, z, x, top, z, rubble ? M.cliff : M.wall);
            if (!rubble) {
                grid.set(x, top, z, M.paving);
            }
        }
    }
}
