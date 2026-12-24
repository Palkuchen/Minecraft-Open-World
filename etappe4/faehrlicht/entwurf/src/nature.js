import { crown } from "./harbour.js";
import { footprint } from "./houses.js";
import { M } from "./materials.js";
import { chance, hills } from "./noise.js";
import { AREAS, HILL, LEVELS, SEA_LEVEL, SHIPYARD, WEST_GATE } from "./plan.js";
import { lampPost } from "./places.js";
import { isWestRoad } from "./coast.js";
import { isStreet, levelAt } from "./relief.js";
import { groundAt } from "./terrain.js";

const CELL = 7;
const WILD_TREES = 0.62;
const TOWN_TREES = 0.3;
const FLOWERS = 0.05;
const LAMP_CELL = 26;
const LEAVES = [M.leafOrange, M.leafOrange, M.leafGold, M.leafGreen];

export function plant(grid, houses) {
    const boxes = houses.map(footprint);
    const { west, east, north, south } = grid.bounds;
    for (let z = north + 4; z < south - 4; z += CELL) {
        for (let x = west + 4; x < east; x += CELL) {
            const [treeX, treeZ] = [x + Math.floor(chance(x, z, 41) * 5), z + Math.floor(chance(x, z, 42) * 5)];
            if (isFree(treeX, treeZ, boxes)) {
                plantTree(grid, treeX, treeZ);
            }
        }
    }
    for (let z = north; z <= south; z++) {
        for (let x = west; x <= east; x++) {
            const ground = groundAt(x, z);
            const soil = grid.get(x, ground, z);
            if ((soil === M.grass || soil === M.meadow) && chance(x, z, 45) < FLOWERS && hills(x, z, 12, 46) > 0) {
                grid.setIfAir(x, ground + 1, z, [M.bloomPink, M.bloomWhite, M.bush][Math.floor(chance(x, z, 47) * 3)]);
            }
        }
    }
    LEVELS.slice(1).forEach((level) => lightStreet(grid, level));
}

function isFree(x, z, boxes) {
    if (groundAt(x, z) <= SEA_LEVEL + 2 || Math.hypot(x - HILL.x, z - HILL.z) < HILL.radius) {
        return false;
    }
    for (const [dx, dz] of [[0, 0], [3, 0], [-3, 0], [0, 3], [0, -3]]) {
        if (isStreet(x + dx, z + dz) || isWestRoad(x + dx, z + dz) || levelAt(x + dx, z + dz) !== levelAt(x, z) || Math.abs(groundAt(x + dx, z + dz) - groundAt(x, z)) > 2) {
            return false;
        }
    }
    const nearHouse = boxes.some((box) => x > box.west - 4 && x < box.east + 4 && z > box.north - 4 && z < box.south + 4);
    const nearPlace = [...AREAS, { ...WEST_GATE, radius: 10 }, { ...SHIPYARD, radius: 17 }].some((area) => Math.hypot(x - area.x, z - area.z) < area.radius + 3);
    return !nearHouse && !nearPlace;
}

function plantTree(grid, x, z) {
    const inTown = levelAt(x, z) >= 0;
    const forest = hills(x, z, 40, 43) * 0.35;
    if (chance(x, z, 44) > (inTown ? TOWN_TREES : WILD_TREES + forest)) {
        return;
    }
    const ground = groundAt(x, z);
    const tall = inTown ? 0 : Math.floor(chance(x, z, 48) * 4);
    const leaf = LEAVES[Math.floor(chance(x, z, 49) * LEAVES.length)];
    if (!inTown && hills(x, z, 60, 50) > 0.35) {
        grid.fill(x, ground + 1, z, x, ground + 4, z, M.trunk);
        for (let layer = 0; layer < 5; layer++) {
            crown(grid, x, ground + 4 + layer * 2, z, Math.max(1, 4 - layer), 1, M.leafDark);
        }
        return;
    }
    grid.fill(x, ground + 1, z, x, ground + 5 + tall, z, M.trunk);
    crown(grid, x, ground + 7 + tall, z, inTown ? 2 : 3, inTown ? 2 : 3 + (tall % 2), leaf);
}

function lightStreet(grid, level) {
    const lamps = Math.floor((level.reach * level.street * Math.PI) / 180 / LAMP_CELL);
    for (let step = -lamps; step <= lamps; step++) {
        const angle = ((step + 0.5) * LAMP_CELL) / level.street;
        const x = Math.round(-(level.street + 3.6) * Math.cos(angle));
        const z = Math.round(-(level.street + 3.6) * Math.sin(angle));
        if (levelAt(x, z) >= 0 && Math.abs(z) > 24 && grid.get(x, level.ground + 1, z) === M.air) {
            lampPost(grid, x, level.ground, z);
        }
    }
}
