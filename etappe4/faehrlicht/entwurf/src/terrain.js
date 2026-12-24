import { M } from "./materials.js";
import { chance, hills, lerp, smoothstep } from "./noise.js";
import { AREAS, HILL, LEVELS, MOLES, MOLE_HALF_WIDTH, MOLE_RADIUS, SEA_LEVEL, SQUARE, STAIRS, STREET_HALF_WIDTH, WEST_GATE, stairSpan, toPolar } from "./plan.js";

const DEGREES = 180 / Math.PI;
const BLEND = 16;
const SEABED = 50;
const COAST_X = -10;
const PARAPET_GAP = 2;
const LAMP_EVERY = 11;
const SOIL_DEPTH = 3;
const WALL_THICKNESS = 1.6;
const HILL_SLOPE = 7;
const ROAD_HALF_WIDTH = 2.5;
const PLANTED = 4;

export function levelAt(x, z) {
    const { radius, angle } = toPolar(x, z);
    return LEVELS.findIndex((level) => radius >= level.inner && radius < level.outer && Math.abs(angle) <= level.reach);
}

function natural(x, z) {
    const { radius } = toPolar(x, z);
    const coast = COAST_X + 9 * hills(x, z, 34, 3) - Math.max(0, Math.abs(z) - 120) * 0.25;
    const inland = Math.min(coast - x, radius - LEVELS[0].inner);
    const height = 67 + 19 * smoothstep(radius, 90, 215) + 6 * hills(x, z, 46, 1) + 2 * hills(x, z, 17, 2);
    return lerp(SEABED, height, smoothstep(inland, -8, 17));
}

function distanceToLevel(level, radius, angle) {
    const radial = Math.max(level.inner - radius, radius - level.outer, 0);
    const along = (Math.max(Math.abs(angle) - level.reach, 0) * radius) / DEGREES;
    return Math.hypot(radial, along);
}

function townHeight(x, z) {
    const { radius, angle } = toPolar(x, z);
    const near = LEVELS.map((level) => ({ level, distance: distanceToLevel(level, radius, angle) })).sort((a, b) => a.distance - b.distance)[0];
    if (radius < LEVELS[0].inner) {
        return SEABED;
    }
    return lerp(near.level.ground, natural(x, z), smoothstep(near.distance, 0, BLEND));
}

export function groundAt(x, z) {
    const fromHill = Math.hypot(x - HILL.x, z - HILL.z);
    const height = townHeight(x, z);
    if (fromHill <= HILL.radius) {
        return HILL.ground;
    }
    if (levelAt(x, z) < 0 && x < HILL.x) {
        return Math.round(lerp(HILL.ground, height, smoothstep(fromHill, HILL.radius, HILL.radius + HILL_SLOPE * 3)));
    }
    return Math.round(height);
}

export function isStreet(x, z) {
    const level = LEVELS[levelAt(x, z)];
    if (!level) {
        return false;
    }
    const { radius } = toPolar(x, z);
    const onSquare = level.id === "mittelstadt" && Math.abs(z) <= SQUARE.halfWidth;
    const onAxis = Math.abs(z) <= 4 && radius < HILL.x * -1 - HILL.radius;
    const onStairway = STAIRS.some((stair) => {
        const lower = LEVELS[stair.lower];
        const reachesUpper = level === LEVELS[stair.lower + 1] && radius < level.street;
        const reachesLower = level === lower && radius > level.street;
        return Math.abs(z - stair.z) <= stair.halfWidth && (reachesUpper || reachesLower);
    });
    return level.id === "kai" || onSquare || onAxis || onStairway || Math.abs(radius - level.street) <= STREET_HALF_WIDTH;
}

export function isWestRoad(x, z) {
    if (x > WEST_GATE.x + 24 || x < -249) {
        return false;
    }
    const bend = WEST_GATE.z + 10 * Math.sin((WEST_GATE.x - x) / 22);
    return Math.abs(z - (x > WEST_GATE.x ? WEST_GATE.z : bend)) <= ROAD_HALF_WIDTH;
}

function surface(x, z, ground) {
    if (ground < SEA_LEVEL) {
        return M.sand;
    }
    if (isWestRoad(x, z)) {
        return M.trail;
    }
    if (Math.hypot(x - HILL.x, z - HILL.z) <= HILL.radius) {
        return Math.hypot(x - HILL.x, z - HILL.z) < 13 ? M.pavingWarm : M.grass;
    }
    if (isStreet(x, z)) {
        return hills(x, z, 5, 8) > 0.35 ? M.pavingDark : M.paving;
    }
    if (AREAS.some((area) => area.id === "uebungshof" && Math.hypot(x - area.x, z - area.z) < area.radius)) {
        return M.pavingWarm;
    }
    if (ground <= SEA_LEVEL + 1) {
        return M.sand;
    }
    return hills(x, z, 15, 6) > 0.1 ? M.meadow : M.grass;
}

export function buildTerrain(grid) {
    const { west, east, north, south, bottom } = grid.bounds;
    for (let z = north; z <= south; z++) {
        for (let x = west; x <= east; x++) {
            const ground = groundAt(x, z);
            grid.fill(x, bottom, z, x, ground, z, M.cliff);
            const inTown = levelAt(x, z) >= 0;
            const steep = Math.max(...[[1, 0], [-1, 0], [0, 1], [0, -1]].map(([dx, dz]) => ground - groundAt(x + dx, z + dz)));
            if (!inTown && steep < PLANTED) {
                grid.fill(x, ground - SOIL_DEPTH, z, x, ground, z, M.grass);
            }
            grid.set(x, ground, z, surface(x, z, ground));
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

function nearStair(x, z, upper) {
    return STAIRS.some((stair) => stair.lower + 1 === upper && Math.abs(z - stair.z) <= stair.halfWidth && x > -LEVELS[upper].inner - PARAPET_GAP);
}

/** Every step between two levels is held by a wall with a low parapet and lamps. */
function buildWalls(grid) {
    const { west, east, north, south } = grid.bounds;
    for (let z = north; z <= south; z++) {
        for (let x = west; x <= east; x++) {
            const upper = levelAt(x, z);
            if (upper < 0) {
                continue;
            }
            const level = LEVELS[upper];
            const { radius, angle } = toPolar(x, z);
            if (radius - level.inner >= WALL_THICKNESS) {
                continue;
            }
            const foot = upper === 0 ? SEABED : LEVELS[upper - 1].ground;
            for (let y = foot; y <= level.ground; y++) {
                grid.set(x, y, z, hills(x + z, y * 2, 5, 9) > 0.45 ? M.wallMoss : M.wall);
            }
            const edge = radius - level.inner < 1;
            if (upper > 0 && edge && !nearStair(x, z, upper)) {
                grid.set(x, level.ground + 1, z, M.step);
                const along = Math.round((angle * radius) / DEGREES);
                if (along % LAMP_EVERY === 0 && grid.get(x, level.ground + 2, z - 1) !== M.lamp && grid.get(x + 1, level.ground + 2, z) !== M.lamp) {
                    grid.set(x, level.ground + 2, z, M.lamp);
                }
            }
        }
    }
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
            grid.fill(x, lower.ground, z, x, height, z, descended === 0 || descended === rise ? M.paving : M.step);
            grid.fill(x, height + 1, z, x, upper.ground + 4, z, M.air);
        }
    }
    for (const side of [-1, 1]) {
        const z = stair.z + side * (stair.halfWidth + 1);
        for (let x = west + 1; x < east; x++) {
            const height = upper.ground - Math.max(0, x - (east - rise));
            grid.fill(x, lower.ground, z, x, height + 1, z, M.wall);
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
