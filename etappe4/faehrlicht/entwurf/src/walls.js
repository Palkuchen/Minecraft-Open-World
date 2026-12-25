import { M } from "./materials.js";
import { chance, hills } from "./noise.js";
import { AREAS, LEVELS, SEA_LEVEL, STAIRS, toPolar } from "./plan.js";
import { isRocky, levelAt, patch, wallRadius } from "./relief.js";

const DEGREES = 180 / Math.PI;
const SEABED = 50;
const THICKNESS = 2.8;
const PIER_EVERY = 10;
const PIER_WIDTH = 2;
const ARCH_HALF = 2.6;
const PARAPET_GAP = 2;
/** Wide enough that the rail never breaks where the wall runs diagonally. */
const RAIL_WIDTH = 1.42;
const MASONRY = [M.wallDark, M.wall, M.wall, M.wallLight, M.wallMoss];
const ROCK = [M.rockDark, M.rock, M.cliff, M.wallMoss];
const IVY = [M.leafGreen, M.hedge, M.leafDark];

function nearStair(x, z, upper, margin) {
    return STAIRS.some((stair) => stair.lower + 1 === upper && Math.abs(z - stair.z) <= stair.halfWidth + margin && x > -LEVELS[upper].inner - PARAPET_GAP);
}

/** Every step between two levels is held by masonry with piers and blind arches, or by grown rock. */
export function buildWalls(grid) {
    const { west, east, north, south } = grid.bounds;
    for (let z = north; z <= south; z++) {
        for (let x = west; x <= east; x++) {
            LEVELS.forEach((level, upper) => {
                const { radius, angle } = toPolar(x, z);
                if (Math.abs(angle) > level.reach) {
                    return;
                }
                const depth = radius - wallRadius(upper, angle);
                if (depth >= 0 && depth < THICKNESS && levelAt(x, z) === upper) {
                    buildFace(grid, { x, z, upper, depth, angle });
                } else if (depth >= -1 && depth < 0) {
                    buildRelief(grid, { x, z, upper, angle });
                }
            });
        }
    }
}

const alongWall = (angle, upper) => (angle / DEGREES) * LEVELS[upper].inner;

function bay(angle, upper) {
    const along = alongWall(angle, upper) + PIER_EVERY * 100;
    const number = Math.floor(along / PIER_EVERY);
    return { number, fromMiddle: Math.abs((along % PIER_EVERY) - PIER_EVERY / 2 - PIER_WIDTH / 2) };
}

function isPier(angle, upper) {
    return (alongWall(angle, upper) + PIER_EVERY * 100) % PIER_EVERY < PIER_WIDTH;
}

function buildFace(grid, { x, z, upper, depth, angle }) {
    const ground = LEVELS[upper].ground;
    const foot = upper === 0 ? SEABED : LEVELS[upper - 1].ground;
    const rocky = isRocky(upper, angle);
    const { number, fromMiddle } = bay(angle, upper);
    const arched = !rocky && upper > 0 && number % 2 === 0 && !nearStair(x, z, upper, 4);
    for (let y = foot; y <= ground; y++) {
        const spring = ground - 3;
        const inArch = arched && depth < 1 && y > foot + 1 && fromMiddle < ARCH_HALF - Math.max(0, y - spring + 1);
        if (inArch) {
            grid.set(x, y, z, M.air);
        } else {
            grid.set(x, y, z, faceMaterial({ x, y, z, rocky, ground, foot, depth, arched }));
        }
    }
    const landmark = AREAS.some((area) => area.id === "bugspriet" && Math.hypot(x - area.x, z - area.z) < area.radius);
    if (upper > 0 && depth < RAIL_WIDTH && !nearStair(x, z, upper, 0) && !landmark) {
        buildParapet(grid, { x, z, upper, ground, rocky, angle });
    }
}

function faceMaterial({ x, y, z, rocky, ground, foot, depth, arched }) {
    if (rocky) {
        return y === ground ? M.grass : ROCK[patch(x, Math.floor(y / 2), z, 70, ROCK.length)];
    }
    if (y === ground) {
        return M.step;
    }
    if (y <= foot + 1 || (arched && depth >= 1 && depth < 2)) {
        return M.wallDark;
    }
    return MASONRY[patch(x, y, z, 71, MASONRY.length)];
}

function buildParapet(grid, { x, z, upper, ground, rocky, angle }) {
    if (rocky) {
        grid.set(x, ground + 1, z, chance(x, z, 72) < 0.55 ? M.hedge : M.rock);
        return;
    }
    grid.set(x, ground + 1, z, patch(x, 1, z, 73, 3) ? M.wallLight : M.wallMoss);
    if (!isPier(angle, upper)) {
        return;
    }
    const lampNearby = [[-1, 0], [1, 0], [0, -1], [0, 1], [-1, -1], [1, -1], [-1, 1], [1, 1]].some(([dx, dz]) => grid.get(x + dx, ground + 3, z + dz) === M.lamp);
    grid.set(x, ground + 2, z, M.step);
    if (!lampNearby) {
        grid.set(x, ground + 3, z, M.lamp);
    }
}

/** What stands one block in front of the wall: a plinth, the piers, ivy and fallen rock. */
function buildRelief(grid, { x, z, upper, angle }) {
    const ground = LEVELS[upper].ground;
    const foot = upper === 0 ? SEABED : LEVELS[upper - 1].ground;
    if (nearStair(x, z, upper, 3) || (upper > 0 && levelAt(x, z) !== upper - 1)) {
        return;
    }
    const put = (y, material) => (upper === 0 ? grid.set(x, y, z, material) : grid.setIfAir(x, y, z, material));
    if (isRocky(upper, angle)) {
        const top = foot + 1 + Math.round((ground - foot - 2) * (0.5 + 0.5 * hills(x, z, 5, 74)));
        for (let y = foot + 1; y <= top; y++) {
            put(y, ROCK[patch(x, Math.floor(y / 2), z, 70, ROCK.length)]);
        }
        put(top + 1, chance(x, z, 75) < 0.5 ? M.hedge : M.wallMoss);
        return;
    }
    if (isPier(angle, upper)) {
        for (let y = foot; y < ground; y++) {
            put(y, y === ground - 1 ? M.step : M.wallLight);
        }
        return;
    }
    if (upper === 0) {
        for (let y = foot; y <= SEA_LEVEL; y++) {
            put(y, M.wallDark);
        }
        return;
    }
    const { number, fromMiddle } = bay(angle, upper);
    if (number % 2 === 1 && fromMiddle < 3) {
        const bottom = ground - 1 - Math.floor(chance(x, z, 76) * (ground - foot - 1));
        for (let y = ground; y > bottom && chance(number, upper, 77) < 0.6; y--) {
            put(y, IVY[Math.floor(chance(x + y, z, 78) * IVY.length)]);
        }
    }
}
