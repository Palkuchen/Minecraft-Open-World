import { chance } from "../../../../entwurf/src/noise.js";

const TOP = 73;
const SEED = 31;
const MASONRY = ["stone_bricks", "mossy_stone_bricks", "mossy_stone_bricks", "stone_bricks", "mossy_cobblestone"];
const PIER_EVERY = 4;

/** Two old walls close the yard: one beside haus-2, one beside haus-4. */
export function buildYardWalls(canvas) {
    const beside2 = [[-82, 73], ...Array.from({ length: 9 }, (_, index) => [-82 - index, 74])];
    const beside4 = Array.from({ length: 8 }, (_, index) => [-71, 85 + index]);
    for (const line of [beside2, beside4]) {
        line.forEach((place, index) => raise(canvas, place, index % PIER_EVERY === 0));
    }
}

/** From the ground up. Piers are higher, carry a cap and stand in polished tuff. */
function raise(canvas, [x, z], isPier) {
    let y = TOP;
    while (canvas.isAir(x, y - 1, z)) {
        y--;
    }
    if (!canvas.isAir(x, y, z)) {
        return;
    }
    for (; y <= TOP; y++) {
        canvas.set(x, y, z, isPier ? "polished_tuff" : MASONRY[Math.floor(chance(x + y * 7, z, SEED) * MASONRY.length)]);
    }
    canvas.set(x, y, z, isPier ? "chiseled_tuff_bricks" : "stone_brick_slab");
    if (isPier) {
        canvas.setIfAir(x, y + 1, z, "tuff_brick_slab");
    }
}
