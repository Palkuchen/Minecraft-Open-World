import { inlandAt } from "../../../../../entwurf/src/coast.js";
import { chance, hills } from "../../../../../entwurf/src/noise.js";
import { BOUNDS, SEA_LEVEL } from "../../../../../entwurf/src/plan.js";

const SEED = 860;
const COAST = 12;
const SIDES = [[1, 0], [-1, 0], [0, 1], [0, -1]];
const OVERGROWN = -0.85;
const BANK = ["moss_block", "mossy_cobblestone", "moss_block", "andesite", "stone"];
const TALL = /^(tall_grass|large_fern|peony|lilac|sunflower)$/;
const litter = (x, z) => `leaf_litter[facing=${["north", "east", "south", "west"][Math.floor(chance(x, z, SEED + 1) * 4)]},segment_amount=${1 + Math.floor(chance(x, z, SEED + 2) * 4)}]`;
const petals = (x, z) => `wildflowers[flower_amount=${2 + Math.floor(chance(x, z, SEED + 3) * 3)}]`;

/** Groups of plants. The first plant fills the group, the others stand in it now and then. */
const GROUPS = {
    coast: [["short_dry_grass", "tall_dry_grass", "short_dry_grass"], ["short_dry_grass", "dead_bush", "bush"], ["short_grass", "short_dry_grass", "tall_dry_grass"]],
    pine: [["fern", "fern", "large_fern"], ["short_grass", "fern", "bush"], ["leaf_litter", "fern", "leaf_litter"]],
    leaves: [["leaf_litter", "leaf_litter", "fern"], ["leaf_litter", "short_grass", "bush"], ["fern", "large_fern", "leaf_litter"]],
    meadow: [["short_grass", "tall_grass", "short_grass"], ["short_grass", "oxeye_daisy", "short_grass"], ["wildflowers", "short_grass", "tall_grass"], ["short_grass", "cornflower", "azure_bluet"], ["short_grass", "bush", "firefly_bush"], ["tall_grass", "short_grass", "allium"]],
    town: [["short_grass", "oxeye_daisy", "azure_bluet"], ["wildflowers", "short_grass", "cornflower"], ["short_grass", "white_tulip", "orange_tulip"], ["short_grass", "allium", "lilac"], ["azure_bluet", "short_grass", "peony"]],
    quay: [["short_grass", "short_grass", "fern"]],
    hill: [["short_grass", "short_grass", "oxeye_daisy"], ["short_grass", "short_dry_grass", "wildflowers"]],
};
/** How full a group is and how much of the ground belongs to one. */
const DENSITY = { coast: [0.5, 0.05], pine: [0.5, 0.05], leaves: [0.72, -0.35], meadow: [0.62, 0], town: [0.6, 0.05], hill: [0.45, 0.1], quay: [0.3, 0.1] };
const FOREST_FLOOR = ["podzol", "coarse_dirt", "podzol", "rooted_dirt"];

/** Covers the open soil with groups of plants that belong to the place. */
export function coverGround(site, shade) {
    for (let x = BOUNDS.west; x <= BOUNDS.east; x++) {
        for (let z = BOUNDS.north; z <= BOUNDS.south; z++) {
            const ground = site.ground(x, z);
            if (ground < SEA_LEVEL || site.isRoad(x, z) || !site.isSoil(x, z) || !site.isOpen(x, z)) {
                continue;
            }
            const zone = zoneAt(site, shade, x, z);
            paintSoil(site, zone, x, ground, z);
            plant(site, zone, x, ground, z);
        }
    }
}

function zoneAt(site, shade, x, z) {
    if (site.level(x, z) >= 0) {
        return site.level(x, z) === 0 ? "quay" : "town";
    }
    if (site.isOnHill(x, z)) {
        return "hill";
    }
    const above = shade.get(`${x},${z}`);
    if (above === "pine" || above === "dead") {
        return "pine";
    }
    if (above && above !== "shrub") {
        return "leaves";
    }
    return inlandAt(x, z) < COAST ? "coast" : "meadow";
}

/** Woods have a dark floor, and the edges of natural steps are overgrown. */
function paintSoil(site, zone, x, ground, z) {
    if (!site.canvas.allows(x, ground, z) || site.level(x, z) >= 0) {
        return;
    }
    const lowest = Math.min(...SIDES.map(([dx, dz]) => site.ground(x + dx, z + dz)));
    if (lowest < ground) {
        if (hills(x, z, 5, SEED + 4) > OVERGROWN) {
            site.canvas.set(x, ground, z, "moss_block");
        }
        for (let y = lowest + 1; y < ground; y++) {
            if (site.canvas.allows(x, y, z)) {
                site.canvas.set(x, y, z, BANK[Math.floor(chance(x + (y >> 1), z >> 1, SEED + 11) * BANK.length)]);
            }
        }
        return;
    }
    const isWood = zone === "pine" || zone === "leaves";
    if (isWood && hills(x, z, 5, SEED + 5) > 0.15) {
        site.canvas.set(x, ground, z, FOREST_FLOOR[Math.floor(chance(x >> 1, z >> 1, SEED + 6) * FOREST_FLOOR.length)]);
    } else if (zone === "coast" && hills(x, z, 4, SEED + 5) > 0.5) {
        site.canvas.set(x, ground, z, "coarse_dirt");
    }
}

function plant(site, zone, x, ground, z) {
    const [share, from] = DENSITY[zone];
    if (hills(x, z, 7, SEED + 7) < from || chance(x, z, SEED + 8) > share || site.isSecret(x, z)) {
        return;
    }
    const groups = GROUPS[zone];
    const group = groups[Math.floor(((hills(x, z, 13, SEED + 9) + 1) / 2) * groups.length * 0.999)];
    const luck = chance(x, z, SEED + 10);
    const name = luck < 0.68 ? group[0] : luck < 0.88 ? group[1] : group[2];
    if (TALL.test(name)) {
        if (site.canvas.isAir(x, ground + 2, z) && site.canvas.allows(x, ground + 2, z)) {
            site.canvas.set(x, ground + 1, z, `${name}[half=lower]`);
            site.canvas.set(x, ground + 2, z, `${name}[half=upper]`);
        }
        return;
    }
    site.canvas.set(x, ground + 1, z, name === "leaf_litter" ? litter(x, z) : name === "wildflowers" ? petals(x, z) : name);
}
