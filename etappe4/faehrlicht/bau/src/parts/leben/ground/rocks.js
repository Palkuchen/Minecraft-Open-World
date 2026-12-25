import { inlandAt } from "../../../../../entwurf/src/coast.js";
import { chance, hills } from "../../../../../entwurf/src/noise.js";
import { BOUNDS, SEA_LEVEL, toPolar } from "../../../../../entwurf/src/plan.js";

const SEED = 820;
const TRIES = 9000;
const STONE = ["andesite", "stone", "tuff", "stone", "cobblestone"];
const SHORE = ["tuff", "andesite", "cobbled_deepslate", "tuff"];
const MOLES = 100;
const SHALLOW = 58;

/** Boulders, mostly half sunk into the slope, and rocks in the shallows around the island. */
export function scatterRocks(site) {
    for (let step = 0; step < TRIES; step++) {
        const x = BOUNDS.west + 45 + Math.floor(chance(step, 0, SEED) * 290);
        const z = BOUNDS.north + 6 + Math.floor(chance(step, 1, SEED) * (BOUNDS.south - BOUNDS.north - 12));
        const size = 0.9 + chance(step, 2, SEED) ** 2 * 2;
        const ground = site.ground(x, z);
        const inland = inlandAt(x, z);
        const isCluster = hills(x, z, 11, SEED + 1) > 0.45;
        if (site.level(x, z) >= 0 || site.isOnHill(x, z) || site.isSecret(x, z, 3) || chance(step, 3, SEED) > (isCluster ? 0.55 : 0.03)) {
            continue;
        }
        if (ground < SEA_LEVEL && (ground < SHALLOW || inland < -9 || toPolar(x, z).radius < MOLES)) {
            continue;
        }
        const isWet = ground <= SEA_LEVEL;
        layBoulder(site, x, isWet ? Math.max(ground, SEA_LEVEL - 1) : ground, z, size, isWet);
    }
}

function layBoulder(site, x, y, z, size, isWet) {
    const reach = Math.ceil(size + 0.5);
    const cells = [];
    for (let dx = -reach; dx <= reach; dx++) {
        for (let dz = -reach; dz <= reach; dz++) {
            const top = heightOf(x, z, dx, dz, size);
            if (top <= 0) {
                continue;
            }
            const [cellX, cellZ] = [x + dx, z + dz];
            const ground = site.ground(cellX, cellZ);
            const isBare = site.isOpen(cellX, cellZ) || (isWet && site.nameAt(cellX, ground + 1, cellZ) === "water");
            if (!isBare || site.isRoad(cellX, cellZ, 2) || (!isWet && !site.isSoil(cellX, cellZ))) {
                return false;
            }
            cells.push([cellX, ground, cellZ, y + top]);
        }
    }
    const mix = isWet ? SHORE : STONE;
    const main = Math.floor(chance(x, z, SEED + 2) * mix.length);
    for (const [cellX, ground, cellZ, top] of cells) {
        for (let height = ground + 1; height <= top; height++) {
            const isOther = hills(cellX + height * 3, cellZ, 3, SEED + 3) > 0.35;
            site.canvas.set(cellX, height, cellZ, height <= ground + 1 && !isWet && chance(cellX, cellZ, SEED + 4) < 0.3 ? "mossy_cobblestone" : mix[(main + (isOther ? 1 : 0)) % mix.length]);
        }
        if (top > ground && !isWet && chance(cellX, cellZ, SEED + 5) < 0.3) {
            site.canvas.set(cellX, top + 1, cellZ, "moss_carpet");
        }
        site.claim(cellX, cellZ);
    }
    return cells.length > 0;
}

function heightOf(x, z, dx, dz, size) {
    const stretch = 0.75 + chance(x, z, SEED + 6) * 0.5;
    const distance = Math.hypot(dx * stretch, dz / stretch) + (chance(x + dx, z + dz, SEED + 7) - 0.5) * 0.5;
    return distance >= size ? 0 : Math.round(Math.sqrt(size ** 2 - distance ** 2) * 0.95);
}
