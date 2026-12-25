const HALF = 3;
const EAVES = 3;

/** An open shelter against the rail. Spears, blades and shields stand ready for practice. */
export function buildWeaponRack(canvas, place) {
    const frame = canvas.facing("south", place);
    frame.fill([-HALF, 0, 0], [HALF, 0, 1], "spruce_planks");
    frame.fill([-HALF + 1, 1, 0], [HALF - 1, 2, 0], "spruce_planks");
    frame.fill([-HALF + 1, EAVES, 0], [HALF - 1, EAVES, 0], "stripped_dark_oak_log[axis=x]");
    for (const side of [-HALF, HALF]) {
        frame.fill([side, 1, 0], [side, EAVES, 0], "stripped_dark_oak_log[axis=y]");
        frame.fill([side, 1, 1], [side, EAVES - 1, 1], "dark_oak_fence");
        frame.set(side, EAVES, 1, "stripped_dark_oak_log[axis=z]");
    }
    for (let x = -HALF - 1; x <= HALF + 1; x++) {
        frame.set(x, EAVES + 1, 0, "dark_oak_slab[type=top]");
        frame.set(x, EAVES + 1, 1, "dark_oak_slab");
        frame.set(x, EAVES, 2, "dark_oak_slab[type=top]");
    }
    hangWeapons(frame);
}

function hangWeapons(frame) {
    frame.set(-2, 1, 1, "spruce_fence");
    frame.set(-2, 2, 1, "waxed_lightning_rod[facing=up]");
    frame.set(-1, 1, 1, "dark_oak_slab");
    frame.set(-1, 2, 1, "waxed_copper_trapdoor[facing=south,half=bottom,open=true]");
    frame.set(0, 1, 1, "grindstone[face=floor,facing=east]");
    frame.set(0, EAVES, 1, "lantern[hanging=true]");
    frame.set(1, 1, 1, "dark_oak_slab");
    frame.set(1, 2, 1, "dark_oak_trapdoor[facing=south,half=bottom,open=true]");
    frame.set(2, 1, 1, "iron_bars");
    frame.set(2, 2, 1, "iron_bars");
    frame.set(-HALF, 1, 2, "barrel[facing=up]");
    frame.set(HALF, 1, 2, "smithing_table");
}
