import { GATE_BACK as BACK, GATE_PIER as PIER, GROUND, inward, outward } from "./site.js";

const PASSAGE = { west: -151, east: -150, floor: GROUND, ceiling: 82 };
const NICHE = { from: 8, to: 10, top: 82, crest: 84 };

/** Room for a later gate: an empty arch beside the ribs, open to the town wall behind it. */
export function buildNiche(canvas, side) {
    const x = BACK;
    canvas.fill([x, GROUND + 1, side * PIER], [x + 1, NICHE.crest, side * PIER], "tuff_bricks");
    canvas.set(x + 1, GROUND + 1, side * PIER, "polished_tuff");
    canvas.set(x + 1, NICHE.crest, side * PIER, "polished_tuff_stairs[facing=west]");
    canvas.fill([x, NICHE.top + 1, side * NICHE.from], [x, NICHE.crest, side * NICHE.to], "tuff_bricks");
    canvas.set(x, NICHE.top, side * NICHE.from, `tuff_brick_stairs[facing=${inward(side)},half=top]`);
    canvas.set(x, NICHE.top, side * NICHE.to, `tuff_brick_stairs[facing=${outward(side)},half=top]`);
    canvas.set(x + 1, NICHE.top + 1, side * 9, "stripped_oak_log[axis=x]");
    canvas.set(x + 1, NICHE.top + 1, side * 8, `dark_oak_stairs[facing=${outward(side)},half=top]`);
    canvas.set(x + 1, NICHE.top + 1, side * 10, `dark_oak_stairs[facing=${inward(side)},half=top]`);
    canvas.fill([x, NICHE.crest + 1, side * PIER], [x, NICHE.crest + 1, side * NICHE.to], "tuff_brick_slab");
    canvas.fill([x, GROUND + 1, side * NICHE.from], [x + 1, GROUND + 1, side * NICHE.to], "polished_tuff_slab");
    canvas.set(x, NICHE.top, side * 9, "lantern[hanging=true]");
}

/** A covered gap between the back of the gate and the town wall. Only its south end is open. */
export function buildPassage(canvas) {
    const { west, east, floor, ceiling } = PASSAGE;
    canvas.fill([west, floor, -8], [east, floor, 8], "tuff_bricks");
    canvas.fill([west, floor + 1, -8], [east, ceiling + 1, 8], "air");
    canvas.fill([west, ceiling, -7], [east, ceiling + 1, 7], (x, y, z) => (y === ceiling && z % 3 === 0 ? "stripped_dark_oak_log[axis=x]" : "spruce_planks"));
    canvas.fill([west, floor + 1, -7], [east, ceiling + 1, -4], "tuff_bricks");
    canvas.fill([west - 1, floor + 1, -8], [west - 1, ceiling + 1, 8], (x, y, z) => (z % 3 === 0 ? "polished_tuff" : "stone_bricks"));
    canvas.fill([west, ceiling + 1, -2], [west, ceiling + 1, 2], "spruce_planks");
    canvas.set(east, ceiling - 1, 6, "lantern[hanging=true]");
    canvas.set(east, ceiling - 1, -3, "lantern[hanging=true]");
    canvas.set(east, floor + 1, -3, "barrel[facing=up]");
    canvas.set(west, floor + 1, -3, "barrel[facing=south]");
    canvas.set(west, floor + 2, -3, "barrel[facing=up]");
}
