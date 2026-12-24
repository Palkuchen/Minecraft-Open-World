const HAY = "hay_block[axis=y]";

/** Three figures of straw on the west side, all looking at the middle of the yard. */
export function buildDummies(canvas, { x, z, ground }) {
    buildFencer(canvas.facing("east", [x - 8, ground, z - 3]));
    buildQuintain(canvas.facing("east", [x - 10, ground, z + 2]));
    buildGuard(canvas.facing("east", [x - 6, ground, z + 7]));
}

/** A slim figure with stretched arms and a carved face. */
function buildFencer(frame) {
    frame.set(0, 0, 0, "mud_bricks");
    frame.set(0, 1, 0, "spruce_fence");
    frame.set(0, 2, 0, HAY);
    frame.set(-1, 2, 0, "spruce_fence");
    frame.set(1, 2, 0, "spruce_fence");
    frame.set(1, 3, 0, "waxed_lightning_rod[facing=up]");
    frame.set(0, 3, 0, "carved_pumpkin[facing=south]");
    frame.set(0, 4, 0, "brown_carpet");
}

/** A mast with a turning arm: a target on one side, a sack of straw on the other. */
function buildQuintain(frame) {
    frame.set(0, 0, 0, "mud_bricks");
    frame.set(0, 1, 0, "stripped_dark_oak_log[axis=y]");
    for (const [x, z, facing] of [[1, 0, "west"], [-1, 0, "east"], [0, 1, "north"]]) {
        frame.set(x, 1, z, `dark_oak_stairs[facing=${facing}]`);
    }
    frame.fill([0, 2, 0], [0, 4, 0], "dark_oak_fence");
    frame.fill([-2, 5, 0], [2, 5, 0], "stripped_dark_oak_log[axis=x]");
    frame.set(0, 6, 0, "dark_oak_slab");
    frame.set(-2, 4, 0, "iron_chain[axis=y]");
    frame.fill([-2, 2, 0], [-2, 3, 0], HAY);
    frame.set(2, 4, 0, "iron_chain[axis=y]");
    frame.set(2, 3, 0, "target");
}

/** A broad figure behind a shield, with a hat of boards. */
function buildGuard(frame) {
    frame.fill([-1, 0, 0], [1, 0, 0], "mud_bricks");
    frame.fill([-1, 1, 0], [1, 1, 0], "hay_block[axis=x]");
    frame.fill([-1, 2, 0], [1, 2, 0], "hay_block[axis=x]");
    frame.set(0, 2, 0, HAY);
    frame.set(-2, 2, 0, "dark_oak_fence");
    frame.set(2, 2, 0, "dark_oak_fence");
    frame.set(2, 1, 0, "dark_oak_fence");
    frame.set(2, 3, 0, "iron_bars");
    frame.set(0, 3, 0, HAY);
    frame.set(0, 4, 0, "dark_oak_slab");
    frame.fill([-1, 1, 1], [-1, 1, 1], "waxed_copper_trapdoor[facing=south,half=top,open=true]");
    frame.fill([-1, 2, 1], [-1, 2, 1], "waxed_copper_trapdoor[facing=south,half=bottom,open=true]");
}
