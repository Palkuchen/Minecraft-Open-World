import { isWestRoad } from "../../../entwurf/src/coast.js";
import { Grid } from "../../../entwurf/src/grid.js";
import { M, MATERIALS } from "../../../entwurf/src/materials.js";
import { chance, hills } from "../../../entwurf/src/noise.js";
import { HILL, LEVELS, SEA_LEVEL, STAIRS, stairSpan } from "../../../entwurf/src/plan.js";
import { levelAt } from "../../../entwurf/src/relief.js";
import { buildTerrain, groundAt } from "../../../entwurf/src/terrain.js";
import { paveForecourts } from "./forecourts.js";
import { blockFor } from "./palette.js";

const SOIL = new Set([M.grass, M.meadow]);
const PARAPET = new Set([M.wallLight, M.wallMoss]);
const SOLID_TREADS = [["stone_brick_stairs", "stone_bricks"], ["stone_brick_stairs", "stone_bricks"], ["polished_andesite_stairs", "polished_andesite"], ["andesite_stairs", "andesite"], ["mossy_stone_brick_stairs", "mossy_stone_bricks"]];
const SEABED = ["sand", "sand", "gravel", "clay"];
const HILL_STAIR = { halfWidth: 3 };

/** Land, walls, stairs and streets, exactly as the draft measures them. */
export function buildShell(world) {
    const grid = new Grid(world.bounds);
    buildTerrain(grid);
    paveForecourts(grid);
    grid.cells.forEach((material, index) => {
        if (material !== M.air) {
            const [x, y, z] = world.place(index);
            world.set(x, y, z, translate(grid, material, x, y, z));
        }
    });
    STAIRS.forEach((stair) => layTreads(world, stair));
    layHillTreads(world);
    easeRoad(world);
}

function translate(grid, material, x, y, z) {
    const above = grid.get(x, y + 1, z);
    if (SOIL.has(material)) {
        return soil(grid, above, x, y, z);
    }
    if (material === M.sand && y < SEA_LEVEL) {
        return SEABED[Math.floor(((hills(x, z, 9, 91) + 1) / 2) * SEABED.length * 0.99)];
    }
    const { name } = MATERIALS[material];
    if (material === M.lamp && grid.get(x, y - 1, z) === M.lamp) {
        return "air";
    }
    if (PARAPET.has(material) && isRail(grid, x, y, z)) {
        return material === M.wallMoss ? "mossy_stone_brick_wall" : "stone_brick_wall";
    }
    return blockFor(name, x, y, z);
}

/** Soil never shows a bare side: slopes are moss, steep faces are stone. */
function soil(grid, above, x, y, z) {
    const open = [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([dx, dz]) => [M.air, M.water].includes(grid.get(x + dx, y, z + dz)));
    if (above === M.air || MATERIALS[above].size < 1) {
        return open && levelAt(x, z) >= 0 ? "moss_block" : "grass_block";
    }
    if (!open) {
        return "dirt";
    }
    return SOIL.has(above) && grid.get(x, y + 2, z) === M.air ? "moss_block" : blockFor("cliff", x, y, z);
}

/** Only the row on top of a town wall becomes a rail, not masonry with a free top. */
function isRail(grid, x, y, z) {
    const level = LEVELS.some(({ ground }) => y === ground + 1);
    return level && grid.get(x, y + 1, z) === M.air && [M.step, M.grass, M.wall, M.wallLight].includes(grid.get(x, y - 1, z));
}

const tread = (x, z) => SOLID_TREADS[Math.floor(chance(x, z, 92) * SOLID_TREADS.length)][0];

function layTreads(world, stair) {
    const { east } = stairSpan(stair);
    const upper = LEVELS[stair.lower + 1].ground;
    const rise = upper - LEVELS[stair.lower].ground;
    for (let step = 0; step < rise; step++) {
        const x = east - rise + step;
        for (let z = stair.z - stair.halfWidth; z <= stair.z + stair.halfWidth; z++) {
            world.set(x, upper - step, z, `${tread(x, z)}[facing=west]`);
        }
    }
}

function layHillTreads(world) {
    const { ground } = LEVELS.at(-1);
    const start = HILL.x + HILL.radius + 1;
    for (let step = 1; step <= HILL.ground - ground; step++) {
        for (let z = -HILL_STAIR.halfWidth; z <= HILL_STAIR.halfWidth; z++) {
            world.set(start - step, ground + step, z, `${tread(start - step, z)}[facing=west]`);
        }
    }
}

/** Half steps where the road to the landscape climbs a block. */
function easeRoad(world) {
    const { west, east, north, south } = world.bounds;
    for (let z = north + 1; z < south; z++) {
        for (let x = west + 1; x < east; x++) {
            const ground = groundAt(x, z);
            const climbs = isWestRoad(x, z) && [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([dx, dz]) => isWestRoad(x + dx, z + dz) && groundAt(x + dx, z + dz) === ground + 1);
            if (climbs && world.at(x, ground + 1, z).name === "air") {
                world.set(x, ground + 1, z, "mud_brick_slab");
            }
        }
    }
}
