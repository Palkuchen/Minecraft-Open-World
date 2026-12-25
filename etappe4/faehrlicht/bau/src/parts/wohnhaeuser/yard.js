import { chance } from "../../../../entwurf/src/noise.js";

const SOIL = /^(grass_block|dirt|moss_block|coarse_dirt|rooted_dirt|podzol)$/;
const FLOWERS = ["cornflower", "oxeye_daisy", "allium", "azure_bluet", "dandelion", "white_tulip", "orange_tulip", "fern", "short_grass"];
const LEAVES = ["oak_leaves", "azalea_leaves", "flowering_azalea_leaves", "oak_leaves"];
const EDGE = 3;
const PATH = 2;

const isSoil = (frame, x, y, z) => SOIL.test(frame.get(x, y - 1, z).name);
const some = (list, x, z, seed) => list[Math.floor(chance(x, z, seed) * list.length)];

/** One thing per cell, but only where the shell has soil and nothing stands yet. */
function sow(frame, seed, [x0, z0], [x1, z1], share, plants = FLOWERS) {
    for (let x = x0; x <= x1; x++) {
        for (let z = z0; z <= z1; z++) {
            if (frame.isAir(x, 1, z) && isSoil(frame, x, 1, z) && chance(x + 40, z + 40, seed) < share) {
                frame.set(x, 1, z, some(plants, x, z, seed + 1));
            }
        }
    }
}

/** A clipped hedge along the street with beds behind it. The path to the door stays open. */
export function plantHedge({ frame, half, seed }, { reach = half + 1 } = {}) {
    for (const sign of [-1, 1]) {
        for (let x = PATH; x <= reach; x++) {
            if (isSoil(frame, sign * x, 1, EDGE)) {
                frame.setIfAir(sign * x, 1, EDGE, `${some(LEAVES, sign * x, EDGE, seed)}`);
            }
        }
        frame.set(sign * PATH, 1, EDGE, "stone_brick_wall");
        frame.set(sign * PATH, 2, EDGE, sign > 0 ? "lantern" : "potted_flowering_azalea_bush");
    }
    sow(frame, seed, [-reach, 1], [-PATH, 2], 0.6);
    sow(frame, seed, [PATH, 1], [reach, 2], 0.6);
}

/** A low fence with beds behind it. */
export function plantFence({ frame, half, seed, style }, { wood = style.wood, reach = half + 1 } = {}) {
    for (const sign of [-1, 1]) {
        for (let x = PATH; x <= reach; x++) {
            frame.setIfAir(sign * x, 1, EDGE, `${wood}_fence`);
        }
        for (let z = 1; z < EDGE; z++) {
            frame.setIfAir(sign * reach, 1, z, `${wood}_fence`);
        }
    }
    frame.set(-PATH, 2, EDGE, "lantern");
    sow(frame, seed, [-reach, 1], [-PATH, 2], 0.65);
    sow(frame, seed, [PATH, 1], [reach, 2], 0.65);
}

/** Loose beds right under the front windows. */
export function plantBeds({ frame, half, seed }) {
    sow(frame, seed, [-half, 1], [-PATH, 1], 0.9);
    sow(frame, seed, [PATH, 1], [half, 1], 0.9);
    sow(frame, seed, [-half, 2], [-PATH - 1, 2], 0.3);
    sow(frame, seed, [PATH + 1, 2], [half, 2], 0.3);
}

/** Goods of a craftsman beside the door: never in front of it. */
export function putCrates({ frame, half, seed }, { side = -1 } = {}) {
    const x = side * half;
    frame.set(x, 1, 1, "barrel[facing=up]");
    frame.set(x - side, 1, 1, "barrel[facing=south]");
    frame.set(x, 2, 1, chance(seed, 1, 3) < 0.5 ? "lantern" : "potted_fern");
    frame.set(x, 1, 2, "composter[level=0]");
    frame.set(-x, 1, 1, "barrel[facing=up]");
    frame.set(-x, 2, 1, "potted_azure_bluet");
}

/** A net dries on a rack against the wall, floats hang at its lower edge. */
export function hangNet({ sides, style }, { side = "right", from = -1, to = 2, foot = 1 }) {
    const { wall } = sides[side];
    const top = foot + 2;
    for (const x of [from - 1, to + 1]) {
        wall.fill([x, foot, 1], [x, top, 1], `${style.wood}_fence`);
    }
    wall.fill([from - 1, top + 1, 1], [to + 1, top + 1, 1], "stripped_spruce_log[axis=x]");
    wall.fill([from, foot + 1, 1], [to, top, 1], "cobweb");
    for (let x = from; x <= to; x++) {
        if ((x - from) % 2 === 0) {
            wall.set(x, foot, 1, (x - from) % 4 === 0 ? "orange_wool_slab" : "white_wool_slab");
        }
    }
}

/** A rowing boat turned over for the winter: planks, a keel and two oars beside it. */
export function layBoat({ sides }, { side = "left", x: middle = 0, half = 2 }) {
    const { wall } = sides[side];
    for (let x = -half; x <= half; x++) {
        if (Math.abs(x) === half) {
            wall.set(middle + x, 1, 2, `oak_stairs[facing=${x < 0 ? "east" : "west"}]`);
            continue;
        }
        wall.set(middle + x, 1, 1, "spruce_stairs[facing=south]");
        wall.set(middle + x, 1, 2, "spruce_planks");
        wall.set(middle + x, 1, 3, "spruce_stairs[facing=north]");
        wall.set(middle + x, 2, 2, "oak_slab");
    }
}

/** A line between two posts with sheets on it. */
export function hangLaundry({ sides, style }, { side = "back", from = -2, to = 2, z = 2 } = {}) {
    const { wall } = sides[side];
    for (const x of [from - 1, to + 1]) {
        wall.fill([x, 1, z], [x, 3, z], `${style.wood}_fence`);
    }
    wall.fill([from, 3, z], [to, 3, z], "iron_chain[axis=x]");
    for (let x = from; x <= to; x++) {
        if ((x - from) % 5 !== 2) {
            wall.set(x, 2, z, "pale_oak_trapdoor[facing=south,half=top,open=true]");
        }
    }
}

/** Vegetables, herbs and water butt behind the house. */
export function plantKitchenGarden({ sides, half, seed, style }, { side = "back" } = {}) {
    const { wall } = sides[side];
    for (let x = -half + 1; x < half; x++) {
        if (x === 0) {
            continue;
        }
        const plant = ["azalea", "fern", "pumpkin", "short_grass", "flowering_azalea", "melon"][Math.floor(chance(x, 7, seed) * 6)];
        if (isSoil(wall, x, 1, 2)) {
            wall.set(x, 1, 2, plant);
        }
        wall.setIfAir(x, 1, 3, `${style.wood}_trapdoor[facing=north,half=bottom,open=true]`);
    }
    wall.set(half, 1, 1, "water_cauldron[level=3]");
    wall.set(-half, 1, 1, "composter[level=0]");
}

/** Leaves climb up a corner of the house on a trellis. */
export function plantClimber({ sides, seed }, { side = "front", x, height = 4 }) {
    const { wall } = sides[side];
    for (let y = 1; y <= height; y++) {
        wall.set(x, y, 1, some(["azalea_leaves", "flowering_azalea_leaves", "oak_leaves"], y, x, seed));
        if (y > 2 && y % 2 === 1) {
            wall.setIfAir(x + (x > 0 ? -1 : 1), y, 1, "azalea_leaves");
        }
    }
}

/** Four posts and a roof of leaves over a bench and a table. */
export function buildPergola({ sides, style, seed }, { side = "right", from = -2, to = 2 }) {
    const { wall } = sides[side];
    for (const x of [from, to]) {
        wall.fill([x, 1, 3], [x, 2, 3], `${style.wood}_fence`);
        wall.fill([x, 3, 1], [x, 3, 3], "stripped_oak_log[axis=z]");
    }
    for (let x = from; x <= to; x++) {
        wall.setIfAir(x, 3, 3, "stripped_oak_log[axis=x]");
        for (let z = 1; z <= 3; z++) {
            if (chance(x + 9, z, seed) < 0.72) {
                wall.set(x, 4, z, some(["azalea_leaves", "flowering_azalea_leaves", "oak_leaves"], x, z, seed));
            } else {
                wall.setIfAir(x, 4, z, "oak_trapdoor[half=bottom,facing=south]");
            }
        }
        if (/^potted/.test(wall.get(x, 2, 1).name)) {
            wall.set(x, 2, 1, "air");
        }
        if (x > from && x < to) {
            wall.set(x, 1, 1, "oak_stairs[facing=north]");
        }
    }
    wall.set(Math.round((from + to) / 2), 1, 2, "oak_fence");
    wall.set(Math.round((from + to) / 2), 2, 2, "oak_pressure_plate");
    wall.set(from + 1, 2, 3, "lantern[hanging=true]");
}
