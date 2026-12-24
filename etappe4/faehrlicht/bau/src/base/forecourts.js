import { footprint } from "../../../entwurf/src/houses.js";
import { M } from "../../../entwurf/src/materials.js";
import { HOUSES, LEVELS } from "../../../entwurf/src/plan.js";
import { isStreet, levelAt, patch } from "../../../entwurf/src/relief.js";

const COBBLES = [M.paving, M.pavingDark, M.paving, M.pavingMoss];
const YARD = [M.trail, M.trail, M.pavingMoss, M.pavingDark];
const YARD_DEPTH = 5;
const REACH = 16;
const GRAIN = 71;
const SOIL = new Set([M.grass, M.meadow, M.trail]);

/** The seven large houses stand on paved ground: cobbles up to the street, a trodden yard behind. */
export function paveForecourts(grid) {
    for (const house of HOUSES.filter(({ level }) => level > 0)) {
        const { ground } = LEVELS[house.level];
        const { west, east, north, south } = footprint(house);
        for (let z = north; z <= south; z++) {
            for (let x = east + 1; x <= east + REACH && levelAt(x, z) === house.level && !isStreet(x, z); x++) {
                pave(grid, x, ground, z, COBBLES);
            }
            for (let x = west - 1; x >= west - YARD_DEPTH && levelAt(x, z) === house.level; x--) {
                pave(grid, x, ground, z, YARD);
            }
        }
    }
}

function pave(grid, x, ground, z, mix) {
    if (SOIL.has(grid.get(x, ground, z)) && grid.get(x, ground + 1, z) === M.air) {
        grid.set(x, ground, z, mix[patch(x, 0, z, GRAIN, mix.length)]);
    }
}
