import { roadCenter, isWestRoad, onHill } from "./coast.js";
import { footprint } from "./houses.js";
import { M } from "./materials.js";
import { chance, hills } from "./noise.js";
import { AREAS, HILL, LEVELS, SEA_LEVEL, SQUARE, STREET_HALF_WIDTH, toPolar } from "./plan.js";
import { isStreet, levelAt, patch } from "./relief.js";

const COBBLES = [M.pavingDark, M.paving, M.paving, M.pavingLight, M.pavingWarm];
const PATHS = [M.trail, M.trail, M.pavingDark, M.pavingMoss];
const LEDGES = [M.rockDark, M.rock, M.cliff, M.wallMoss, M.grass];
const MOSSY_LEDGES = 0.15;
const QUAY_EDGE = 2;
const SLAB_COURSE = 9;
const FRAYED = 1.6;
const PATH_LIMIT = 16;
const DOOR_WAY = { east: [1, 0], south: [0, 1], north: [0, -1] };

export function surface(x, z, { ground, relief, steep }) {
    if (ground < SEA_LEVEL) {
        return M.sand;
    }
    if (steep && levelAt(x, z) < 0 && chance(x, z, 68) > MOSSY_LEDGES) {
        return LEDGES[patch(x, ground, z, 69, LEDGES.length)];
    }
    if (isWestRoad(x, z)) {
        const wheel = Math.abs(Math.abs(z - roadCenter(x)) - 1.3) < 0.6;
        return wheel ? M.pavingDark : PATHS[patch(x, 0, z, 60, 2)];
    }
    if (onHill(x, z)) {
        return Math.hypot(x - HILL.x, z - HILL.z) < 13 ? M.pavingWarm : M.grass;
    }
    const index = levelAt(x, z);
    if (index >= 0 && relief === 0) {
        const paved = pavement(x, z, index);
        if (paved !== null) {
            return paved;
        }
    }
    if (AREAS.some((area) => area.id === "uebungshof" && Math.hypot(x - area.x, z - area.z) < area.radius)) {
        return M.pavingWarm;
    }
    if (index < 0 && ground <= SEA_LEVEL + 1) {
        return M.sand;
    }
    return hills(x, z, 15, 6) > 0.1 ? M.meadow : M.grass;
}

/** Kerbs run along both sides, a course of large slabs crosses every few blocks, moss creeps in from the edge. */
function pavement(x, z, index) {
    const level = LEVELS[index];
    const { radius, angle } = toPolar(x, z);
    const aside = Math.abs(radius - level.street);
    if (index === 0 && radius < level.inner + QUAY_EDGE) {
        return patch(x, 0, z, 61, 2) ? M.pavingLight : M.step;
    }
    if (isStreet(x, z)) {
        const along = Math.round((angle * Math.PI * level.street) / 180);
        const onSquare = index === 2 && Math.abs(z) <= SQUARE.halfWidth;
        if (!onSquare && aside > STREET_HALF_WIDTH - 1 && aside <= STREET_HALF_WIDTH) {
            return chance(x, z, 62) < 0.2 ? M.pavingMoss : M.pavingDark;
        }
        if (!onSquare && aside < STREET_HALF_WIDTH && along % SLAB_COURSE === 0) {
            return M.pavingLight;
        }
        return COBBLES[patch(x, 0, z, 63, COBBLES.length)];
    }
    if (index === 0) {
        return [M.pavingMoss, M.pavingDark, M.paving, M.trail][patch(x, 0, z, 64, 4)];
    }
    return isStreet(x, z, FRAYED) && chance(x, z, 65) < 0.45 ? M.pavingMoss : null;
}

/** A trodden path from every door to the street. */
export function layDoorPaths(grid, houses) {
    for (const house of houses) {
        const ground = LEVELS[house.level].ground;
        const box = footprint(house);
        const [dx, dz] = DOOR_WAY[house.door ?? "east"];
        let [x, z] = [dx ? box.east + 1 : house.x, dz ? (dz > 0 ? box.south + 1 : box.north - 1) : house.z];
        for (let step = 0; step < PATH_LIMIT && levelAt(x, z) === house.level && !isStreet(x, z); step++) {
            for (const side of [-1, 0, 1]) {
                const [cellX, cellZ] = [x + side * Math.abs(dz), z + side * Math.abs(dx)];
                const soil = grid.get(cellX, ground, cellZ);
                const open = grid.get(cellX, ground + 1, cellZ) === M.air || side !== 0;
                if (open && (soil === M.grass || soil === M.meadow) && (side === 0 || chance(cellX, cellZ, 66) < 0.6)) {
                    grid.set(cellX, ground, cellZ, PATHS[patch(cellX, 0, cellZ, 67, PATHS.length)]);
                }
            }
            x += dx;
            z += dz;
            if (dz && step > 2 && !isStreet(x, z)) {
                x += toPolar(x, z).radius > LEVELS[house.level].street ? 1 : -1;
            }
        }
    }
}
