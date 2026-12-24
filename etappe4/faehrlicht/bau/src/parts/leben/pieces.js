import { chance } from "../../../../entwurf/src/noise.js";
import { pickAt } from "./random.js";

/** Small things. Each one is written into a frame whose front looks south; `y` is the floor block. */

export function bench(frame, [x, y, z], { half = 1, wood = "spruce" } = {}) {
    for (let step = -half; step <= half; step++) {
        frame.set(x + step, y + 1, z, `${wood}_stairs[facing=north]`);
    }
    frame.set(x - half - 1, y + 1, z, `${wood}_trapdoor[facing=west,half=bottom,open=true]`);
    frame.set(x + half + 1, y + 1, z, `${wood}_trapdoor[facing=east,half=bottom,open=true]`);
}

/** Two seats at a table with something to drink. */
export function table(frame, [x, y, z], { wood = "spruce", dish = "potted_cornflower" } = {}) {
    frame.fill([x, y + 1, z], [x + 1, y + 1, z], `${wood}_slab[type=top]`);
    frame.set(x - 1, y + 1, z, `${wood}_stairs[facing=west]`);
    frame.set(x + 2, y + 1, z, `${wood}_stairs[facing=east]`);
    frame.set(x, y + 2, z, dish);
}

export function barrels(frame, [x, y, z], { top = "lantern", seed = 1 } = {}) {
    frame.set(x, y + 1, z, "barrel[facing=up]");
    frame.set(x + 1, y + 1, z, `barrel[facing=${chance(x, z, seed) < 0.5 ? "south" : "up"}]`);
    frame.set(x, y + 2, z, top);
}

const TUB_FLOWERS = ["orange_tulip", "cornflower", "oxeye_daisy", "flowering_azalea", "allium", "azure_bluet", "white_tulip"];
const FACES = [[1, 0, "east"], [-1, 0, "west"], [0, 1, "south"], [0, -1, "north"]];

/** Earth in a wooden box. */
export function flowerTub(frame, [x, y, z], { wood = "spruce", seed = 2 } = {}) {
    frame.set(x, y + 1, z, "moss_block");
    frame.set(x, y + 2, z, pickAt(TUB_FLOWERS, x + y, z, seed));
    FACES.forEach(([dx, dz, facing]) => frame.set(x + dx, y + 1, z + dz, `${wood}_trapdoor[facing=${facing},half=bottom,open=true]`));
}

/** Sawn logs between two posts, their cut ends to the front, under a narrow roof. */
export function woodStack(frame, [x, y, z], { wide = 3, high = 2, wood = "spruce", roof = true } = {}) {
    for (const post of [-1, wide]) {
        frame.fill([x + post, y + 1, z], [x + post, y + high + (roof ? 1 : 0), z], `${wood}_fence`);
    }
    for (let dx = 0; dx < wide; dx++) {
        for (let dy = 1; dy <= high; dy++) {
            const isMissing = dy === high && chance(dx, high + wide, 5) < 0.3;
            if (!isMissing) {
                frame.set(x + dx, y + dy, z, `${pickAt([wood, wood, "oak"], x + dx, dy, 6)}_log[axis=z]`);
            }
        }
    }
    if (roof) {
        frame.fill([x - 1, y + high + 2, z], [x + wide, y + high + 2, z], `${wood}_slab`);
    }
}

/** A handcart that leans on its shafts. */
export function cart(frame, [x, y, z], { load = "hay_block", wood = "spruce" } = {}) {
    for (let step = -1; step <= 1; step++) {
        frame.set(x + step, y + 1, z, `${wood}_slab[type=top]`);
    }
    frame.set(x, y + 1, z + 1, "dark_oak_trapdoor[facing=south,half=bottom,open=true]");
    frame.set(x, y + 1, z - 1, "dark_oak_trapdoor[facing=north,half=bottom,open=true]");
    frame.set(x + 2, y + 1, z, `${wood}_stairs[facing=west,half=top]`);
    frame.set(x - 1, y + 2, z, load);
    frame.set(x, y + 2, z, "barrel[facing=up]");
}

const SHEETS = ["pale_oak_trapdoor", "birch_trapdoor", "pale_oak_trapdoor"];

/** A line between two posts with sheets on it. */
export function washingLine(frame, [x, y, z], { wide = 5, wood = "spruce", seed = 8 } = {}) {
    for (const post of [0, wide + 1]) {
        frame.fill([x + post, y + 1, z], [x + post, y + 3, z], `${wood}_fence`);
    }
    for (let step = 1; step <= wide; step++) {
        frame.set(x + step, y + 3, z, "iron_chain[axis=x]");
        if (chance(x + step, z, seed) < 0.75) {
            frame.set(x + step, y + 2, z, `${SHEETS[step % 3]}[facing=south,half=top,open=true]`);
        }
    }
}

/** A net hangs on a rack behind a low rail, so that nobody walks into it. */
export function netRack(frame, [x, y, z], { wide = 4, wood = "spruce" } = {}) {
    for (const post of [0, wide + 1]) {
        frame.fill([x + post, y + 1, z], [x + post, y + 3, z], `${wood}_fence`);
    }
    frame.fill([x, y + 4, z], [x + wide + 1, y + 4, z], `stripped_${wood}_log[axis=x]`);
    for (let step = 1; step <= wide; step++) {
        frame.set(x + step, y + 1, z, `${wood}_fence`);
        frame.set(x + step, y + 3, z, "cobweb");
        frame.set(x + step, y + 2, z, step % 3 === 0 ? "orange_wool_slab[type=top]" : "cobweb");
    }
}

/** A planted rowing boat. */
export function flowerBoat(frame, [x, y, z], { half = 2, wood = "dark_oak" } = {}) {
    for (let step = -half; step <= half; step++) {
        const isEnd = Math.abs(step) === half;
        if (isEnd) {
            frame.set(x + step, y + 1, z, `${wood}_stairs[facing=${step < 0 ? "west" : "east"}]`);
            continue;
        }
        frame.set(x + step, y + 1, z, "moss_block");
        frame.set(x + step, y + 2, z, pickAt(TUB_FLOWERS, x + step, z + y, 9));
        frame.set(x + step, y + 1, z + 1, `${wood}_trapdoor[facing=south,half=bottom,open=true]`);
        frame.set(x + step, y + 1, z - 1, `${wood}_trapdoor[facing=north,half=bottom,open=true]`);
    }
}

export function scarecrow(frame, [x, y, z]) {
    frame.set(x, y + 1, z, "spruce_fence");
    frame.set(x, y + 2, z, "hay_block[axis=y]");
    frame.set(x - 1, y + 2, z, "spruce_fence");
    frame.set(x + 1, y + 2, z, "spruce_fence");
    frame.set(x, y + 3, z, "carved_pumpkin[facing=south]");
}

/** The bow of an old boat, set upright. A lantern hangs where the figurehead was. */
export function bowShrine(frame, [x, y, z]) {
    frame.fill([x - 1, y + 1, z - 1], [x + 1, y + 1, z - 1], "polished_tuff");
    frame.fill([x - 1, y + 1, z], [x + 1, y + 1, z], "tuff_bricks");
    frame.fill([x - 1, y + 1, z + 1], [x + 1, y + 1, z + 1], "tuff_brick_stairs[facing=north]");
    frame.fill([x, y + 2, z - 1], [x, y + 5, z - 1], "stripped_dark_oak_log[axis=y]");
    for (const side of [-1, 1]) {
        frame.fill([x + side, y + 2, z - 1], [x + side, y + 3, z - 1], "spruce_planks");
        frame.set(x + side, y + 4, z - 1, `spruce_stairs[facing=${side > 0 ? "west" : "east"}]`);
        frame.set(x + side, y + 2, z, side > 0 ? "candle[candles=3,lit=true]" : "potted_azure_bluet");
    }
    frame.set(x, y + 5, z, "dark_oak_fence");
    frame.set(x, y + 4, z, "lantern[hanging=true]");
    frame.set(x, y + 6, z - 1, "dark_oak_slab");
}

/** Piled stones with a light, as on a mountain path. */
export function cairn(frame, [x, y, z], light = "lantern") {
    frame.set(x, y + 1, z, "mossy_cobblestone");
    frame.set(x + 1, y + 1, z, "andesite_slab");
    frame.set(x - 1, y + 1, z, "cobblestone_stairs[facing=east]");
    frame.set(x, y + 1, z + 1, "stone_stairs[facing=north]");
    frame.set(x, y + 2, z, "andesite_wall");
    frame.set(x, y + 3, z, light);
}
