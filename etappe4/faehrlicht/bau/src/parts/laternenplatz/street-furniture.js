import { GROUND, inward } from "./site.js";

const MAST_TOP = GROUND + 6;

/** The lamp of this square: a small upturned boat that shelters two lanterns. */
export function buildLampMast(canvas, x, z) {
    canvas.set(x, GROUND + 1, z, "polished_tuff");
    canvas.set(x, GROUND + 2, z, "polished_tuff_wall");
    canvas.fill([x, GROUND + 3, z], [x, MAST_TOP, z], "dark_oak_fence");
    canvas.set(x, MAST_TOP + 1, z, "dark_oak_planks");
    canvas.set(x, MAST_TOP + 2, z, "spruce_slab");
    for (const side of [-1, 1]) {
        canvas.set(x, MAST_TOP, z + side, "dark_oak_fence");
        canvas.set(x, MAST_TOP - 1, z + side, "lantern[hanging=true]");
        canvas.set(x, MAST_TOP + 1, z + side, `dark_oak_stairs[facing=${inward(side)}]`);
    }
}

/** Three seats between two arm rests. `facing` is where the guests look. */
export function buildBench(canvas, place, facing) {
    const frame = canvas.facing(facing, place);
    for (let x = -1; x <= 1; x++) {
        frame.set(x, 1, 0, "spruce_stairs[facing=north]");
    }
    frame.set(-2, 1, 0, "spruce_trapdoor[facing=west,half=bottom,open=true]");
    frame.set(2, 1, 0, "spruce_trapdoor[facing=east,half=bottom,open=true]");
}
