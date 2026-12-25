import { bed } from "../../kit/furniture.js";

const CEILING = 4;

/** A small room in the foot of the north tower: a bunk, a table, stores and tools. */
export function furnishGuardRoom(canvas, { west, east, north, south }, ground) {
    const door = north + 2;
    canvas.fill([west + 1, ground, north + 1], [east - 1, ground, south - 1], "spruce_planks");
    canvas.fill([west + 1, ground + CEILING, north + 1], [east - 1, ground + CEILING, south - 1], "spruce_planks");
    canvas.set(east, ground + 1, door, "spruce_door[facing=west,half=lower]");
    canvas.set(east, ground + 2, door, "spruce_door[facing=west,half=upper]");
    canvas.set(east, ground + 3, door, "chiseled_tuff_bricks");
    canvas.set(west, ground + 2, door, "glass_pane");
    bed(canvas.facing("east", [west + 1, ground, north + 1]), "spruce", "light_gray");
    canvas.set(west + 1, ground + 1, south - 1, "barrel[facing=up]");
    canvas.set(west + 1, ground + 2, south - 1, "lantern");
    canvas.set(west + 2, ground + 1, south - 1, "spruce_slab[type=top]");
    canvas.set(west + 2, ground + 2, south - 1, "potted_fern");
    canvas.set(west + 3, ground + 1, south - 1, "spruce_stairs[facing=west]");
    canvas.set(west + 1, ground + 3, north + 1, "spruce_slab[type=top]");
    canvas.set(east - 1, ground + 3, door, "lantern[hanging=true]");
}

/** The post of the guard: a roof against the south tower with a bench, a fire and spears. */
export function buildGuardPorch(canvas, { x, ground, north, south }) {
    const eave = ground + 4;
    canvas.fill([x, ground, north], [x + 3, ground, south], "spruce_planks");
    for (const z of [north, south - 1]) {
        canvas.set(x + 2, ground + 1, z, "polished_tuff");
        canvas.fill([x + 2, ground + 2, z], [x + 2, eave - 1, z], "dark_oak_fence");
    }
    canvas.fill([x + 2, eave, north], [x + 2, eave, south - 1], "stripped_dark_oak_log[axis=z]");
    for (let z = north; z <= south; z++) {
        canvas.set(x, eave + 1, z, "dark_oak_slab[type=top]");
        canvas.set(x + 1, eave + 1, z, "dark_oak_slab");
        canvas.set(x + 2, eave + 1, z, "dark_oak_slab");
        canvas.set(x + 3, eave, z, "dark_oak_slab[type=top]");
    }
    canvas.fill([x, ground + 1, north + 1], [x, ground + 1, north + 2], "spruce_stairs[facing=west]");
    canvas.set(x, ground + 1, north, "barrel[facing=up]");
    canvas.set(x + 2, eave - 1, north + 2, "lantern[hanging=true]");
}
