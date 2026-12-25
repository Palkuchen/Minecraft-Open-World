import { chance } from "../../../../../entwurf/src/noise.js";
import { barrels, bench, cart, flowerBoat, flowerTub, netRack, scarecrow, table, washingLine, woodStack } from "../pieces.js";
import { pickAt } from "../random.js";

const EARTH = ["coarse_dirt", "packed_mud", "coarse_dirt", "rooted_dirt"];
const FLAGS = ["mossy_cobblestone", "andesite", "tuff_bricks", "mossy_stone_bricks", "stone_bricks"];
const GRASS = null;

const worn = (share, mix = EARTH, seed = 800) => (x, z) => (chance(x + 60, z + 60, seed) < share ? pickAt(mix, x + 60, z + 60, seed + 1) : GRASS);

/** A fence around the yard with an open gap at the front. */
function fence(yard, { wood = "spruce", gap = [0, 1], light = true } = {}) {
    const [halfX, halfZ] = yard.half;
    yard.put((frame) => {
        for (let x = -halfX; x <= halfX; x++) {
            for (let z = -halfZ; z <= halfZ; z++) {
                const isEdge = Math.abs(x) === halfX || Math.abs(z) === halfZ;
                if (isEdge && !(z === halfZ && x >= gap[0] - 1 && x <= gap[1])) {
                    frame.set(x, 1, z, `${wood}_fence`);
                }
            }
        }
        if (light) {
            frame.set(gap[1] + 1, 2, halfZ, "lantern");
        }
    });
}

const CROPS = [["pumpkin", "fern", "pumpkin"], ["azalea", "azalea", "azalea"], ["melon", "fern", "azalea"], ["flowering_azalea", "allium", "flowering_azalea"], ["fern", "bush", "short_grass"], ["cornflower", "azure_bluet", "oxeye_daisy"]];

/** Beds in rows, a scarecrow, a water butt and compost. */
export function vegetableGarden(yard, seed) {
    const [halfX, halfZ] = yard.half;
    const isBed = (x, z) => Math.abs(x) < halfX - 1 && Math.abs(z) < halfZ && x !== 0 && x !== 1 && (z + halfZ) % 3 !== 0;
    yard.floor((x, z) => (isBed(x, z) ? "rooted_dirt" : Math.abs(x) < halfX && Math.abs(z) < halfZ ? pickAt(["packed_mud", "coarse_dirt", "packed_mud"], x + 40, z + 40, seed) : GRASS));
    fence(yard);
    yard.put((frame) => scarecrow(frame, [-halfX + 2, 0, -halfZ + 2]));
    yard.put((frame) => {
        for (let x = -halfX; x <= halfX; x++) {
            for (let z = -halfZ; z <= halfZ; z++) {
                const isPost = Math.abs(x + halfX - 2) <= 1 && z === -halfZ + 2;
                if (isBed(x, z) && !isPost && chance(x + 50, z + 50, seed + 1) < 0.96) {
                    const row = CROPS[Math.abs(z * 3 + (x > 0 ? 1 : 0) + seed) % CROPS.length];
                    frame.set(x, 1, z, pickAt(row, x + 50, z + 50, seed + 2));
                }
            }
        }
    });
    yard.put((frame) => frame.set(halfX - 1, 1, -halfZ + 1, "composter[level=6]"));
    yard.put((frame) => frame.set(halfX - 1, 1, halfZ - 1, "water_cauldron[level=3]"));
    return yard.close([0, 0]);
}

/** A hen house on legs with a ramp, straw and a trough. The hens may follow later. */
export function henYard(yard, seed) {
    const [halfX, halfZ] = yard.half;
    yard.floor(worn(0.55, ["coarse_dirt", "rooted_dirt", "coarse_dirt", "podzol"], seed));
    fence(yard);
    yard.put((frame) => henHouse(frame, [-halfX + 2, 0, -halfZ + 2]));
    yard.put((frame) => frame.set(halfX - 1, 1, -halfZ + 1, "hay_block[axis=y]"));
    yard.put((frame) => frame.set(halfX - 2, 1, -halfZ + 1, "hay_block[axis=x]"));
    yard.put((frame) => frame.set(halfX - 1, 1, 1, "water_cauldron[level=2]"));
    yard.put((frame) => frame.fill([halfX - 1, 1, 0], [halfX - 1, 1, -1], "spruce_trapdoor[facing=east,half=bottom,open=false]"));
    return yard.close([0, 0]);
}

function henHouse(frame, [x, y, z]) {
    for (const [dx, dz] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) {
        frame.set(x + dx, y + 1, z + dz, "spruce_fence");
        frame.set(x + dx, y + 3, z + dz, "stripped_spruce_log[axis=y]");
    }
    frame.fill([x - 1, y + 2, z - 1], [x + 1, y + 2, z + 1], "spruce_planks");
    frame.fill([x - 1, y + 3, z], [x + 1, y + 3, z], "oak_planks");
    frame.set(x, y + 3, z, "hay_block[axis=y]");
    frame.set(x, y + 3, z - 1, "oak_planks");
    frame.set(x, y + 3, z + 1, "spruce_trapdoor[facing=south,half=top,open=false]");
    for (let dz = -1; dz <= 1; dz++) {
        frame.set(x - 1, y + 4, z + dz, "dark_oak_stairs[facing=east]");
        frame.set(x + 1, y + 4, z + dz, "dark_oak_stairs[facing=west]");
        frame.set(x, y + 4, z + dz, "spruce_planks");
        frame.set(x, y + 5, z + dz, "dark_oak_slab");
    }
    frame.set(x, y + 1, z + 3, "spruce_stairs[facing=north]");
    frame.set(x, y + 1, z + 2, "spruce_planks");
    frame.set(x, y + 2, z + 2, "spruce_stairs[facing=north]");
}

/** Logs under a roof, a chopping block and a saw horse. */
export function woodYard(yard, seed) {
    const [halfX, halfZ] = yard.half;
    yard.floor(worn(0.7, ["coarse_dirt", "podzol", "packed_mud", "coarse_dirt"], seed));
    yard.put((frame) => woodStack(frame, [-halfX + 1, 0, -halfZ], { wide: 4, high: 3 }));
    yard.put((frame) => woodStack(frame, [halfX - 3, 0, -halfZ + 1], { wide: 3, high: 2, wood: "oak" }));
    yard.put((frame) => {
        frame.set(-1, 1, 1, "stripped_oak_wood[axis=y]");
        frame.set(-2, 1, 1, "campfire[lit=false,facing=east]");
        frame.set(0, 1, 2, "campfire[lit=false,facing=south]");
        frame.set(-1, 2, 1, "oak_pressure_plate");
    });
    yard.put((frame) => {
        frame.set(halfX - 2, 1, 1, "spruce_fence");
        frame.set(halfX, 1, 1, "spruce_fence");
        frame.fill([halfX - 2, 2, 1], [halfX, 2, 1], "stripped_spruce_log[axis=x]");
    });
    yard.put((frame) => barrels(frame, [-halfX, 0, halfZ - 1]));
    return yard.close([1, 0]);
}

/** Benches around a table on flagstones, tubs with flowers and a light. */
export function sittingPlace(yard, seed) {
    const [halfX, halfZ] = yard.half;
    yard.floor((x, z) => (Math.hypot(x / (halfX + 0.4), z / (halfZ + 0.4)) < 0.95 ? pickAt(FLAGS, x + 30, z + 30, seed) : GRASS));
    yard.put((frame) => bench(frame, [0, 0, -halfZ], { half: 1, wood: "dark_oak" }));
    yard.put((frame) => table(frame, [0, 0, 0], { dish: "lantern" }));
    if (halfX > 2) {
        yard.put((frame) => flowerTub(frame, [-halfX + 1, 0, halfZ - 1], { seed }));
    }
    return yard.close([0, 1]);
}

const PETALS = ["cornflower", "allium", "azure_bluet", "oxeye_daisy", "white_tulip", "orange_tulip"];

/** Low round beds, so that nothing stands in the view to the lighthouse. */
export function flowerGarden(yard, seed) {
    const [halfX, halfZ] = yard.half;
    const isWay = (x, z) => x === 0 || z === 0;
    yard.floor((x, z) => (isWay(x, z) ? pickAt(["packed_mud", "tuff_bricks", "packed_mud", "andesite"], x + 20, z + 20, seed) : "moss_block"));
    yard.put((frame) => {
        for (let x = -halfX; x <= halfX; x++) {
            for (let z = -halfZ; z <= halfZ; z++) {
                const isEdge = !isWay(x, z) && (Math.abs(x) === 1 || Math.abs(z) === 1) && !(Math.abs(x) === 1 && Math.abs(z) === 1);
                if (!isWay(x, z) && chance(x + 9, z + 9, seed + 2) < (isEdge ? 0.75 : 0.95)) {
                    const bed = (x > 0 ? 2 : 0) + (z > 0 ? 1 : 0) + Math.floor(Math.abs(x) / 3);
                    frame.set(x, 1, z, chance(x + 9, z + 9, seed + 3) < 0.7 ? PETALS[(bed + seed) % PETALS.length] : pickAt(["fern", "short_grass", "azure_bluet"], x + 9, z + 9, seed));
                }
            }
        }
    });
    return yard.close([0, 0]);
}

/** Lines of washing and the tub beside them. */
export function dryingGreen(yard, seed) {
    const [halfX, halfZ] = yard.half;
    yard.put((frame) => washingLine(frame, [-halfX, 0, -halfZ + 1], { wide: halfX * 2 - 1, seed }));
    yard.put((frame) => washingLine(frame, [-halfX, 0, halfZ - 1], { wide: halfX * 2 - 1, seed: seed + 1 }));
    yard.put((frame) => frame.set(halfX - 1, 1, 0, "water_cauldron[level=3]"));
    yard.put((frame) => frame.set(-halfX + 1, 1, 0, "barrel[facing=up]"));
    return yard.close([0, 0]);
}

/** Crooked fruit trees with a ladder, baskets and a cart. */
export function orchard(yard, seed, { plant }) {
    const [halfX, halfZ] = yard.half;
    [[-halfX + 2, -halfZ + 2], [halfX - 2, -halfZ + 1], [halfX - 1, halfZ - 2], [-halfX + 3, halfZ - 1]].forEach(([x, z], number) => {
        const [worldX, worldZ] = yard.toWorld(x, z);
        plant("fruit", worldX, worldZ, (number + seed) % 3);
    });
    yard.put((frame) => cart(frame, [0, 0, 0], { load: "composter[level=5]" }));
    yard.put((frame) => frame.set(-halfX, 1, 0, "composter[level=4]"));
    yard.put((frame) => barrels(frame, [halfX - 4, 0, halfZ]));
    return yard.close([0, 2]);
}

/** Nets, floats and a boat that will not sail again. */
export function netYard(yard, seed) {
    const [halfX, halfZ] = yard.half;
    yard.floor(worn(0.4, EARTH, seed));
    yard.put((frame) => netRack(frame, [-halfX, 0, -halfZ], { wide: Math.min(6, halfX * 2 - 1) }));
    yard.put((frame) => flowerBoat(frame, [halfX - 2, 0, halfZ - 1]));
    yard.put((frame) => barrels(frame, [-halfX, 0, halfZ - 1]));
    return yard.close([0, 0]);
}
