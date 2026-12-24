const REACH = 3;
const DEEP = 3;

/** A glazed lean-to for plants, entered from the room through a door in the side wall. */
export function buildGlasshouse({ sides, style, plan }, { side = "right" }) {
    const { wall } = sides[side];
    const door = `${plan.accent}_door`;
    const post = `${style.frame}[axis=y]`;
    const isRib = (x) => Math.abs(x) % REACH === 0;
    for (let x = -REACH; x <= REACH; x++) {
        for (let z = 1; z <= DEEP; z++) {
            const isWall = z === DEEP || Math.abs(x) === REACH;
            wall.fill([x, 1, z], [x, 4, z], "air");
            if (isWall) {
                wall.set(x, 1, z, isRib(x) && z === DEEP ? post : "stone_bricks");
                wall.fill([x, 2, z], [x, 3, z], isRib(x) && z === DEEP ? post : "glass_pane");
            }
            wall.set(x, 4, z, isRib(x) ? `${style.frame}[axis=z]` : z === DEEP ? `${style.frame}[axis=x]` : "glass");
        }
    }
    wall.set(0, 1, 0, `${door}[facing=south,half=lower]`);
    wall.set(0, 2, 0, `${door}[facing=south,half=upper]`);
    wall.set(0, 3, 0, `${style.frame}[axis=x]`);
    const beds = [[-2, 1, "flowering_azalea"], [-2, 2, "fern"], [2, 1, "azalea"], [2, 2, "allium"]];
    for (const [x, z, plant] of beds) {
        wall.set(x, 1, z, "moss_block");
        wall.set(x, 2, z, plant);
    }
    wall.set(1, 1, 2, "oak_slab[type=top]");
    wall.set(1, 2, 2, "potted_cornflower");
    wall.set(0, 3, 2, "lantern[hanging=true]");
    return { name: "glasshouse", at: wall.toWorld(0, 1, 1) };
}

/** Straw hives on a bench under a small roof, beds of flowers in front. */
export function setHives({ sides, style }, { side = "right" }) {
    const { wall } = sides[side];
    for (const x of [-2, 0, 2]) {
        wall.set(x, 1, 1, "oak_planks");
        wall.set(x, 2, 1, "hay_block[axis=y]");
        wall.set(x, 3, 1, "birch_slab");
        wall.set(x, 1, 2, "oak_trapdoor[facing=south,half=top]");
    }
    for (const x of [-3, -1, 1, 3]) {
        wall.set(x, 1, 1, "oak_slab[type=top]");
    }
    for (let x = -4; x <= 4; x++) {
        if (/grass_block|dirt|moss_block/.test(wall.get(x, 0, 3).name)) {
            wall.set(x, 1, 3, ["cornflower", "allium", "oxeye_daisy", "dandelion", "azure_bluet"][(x + 5) % 5]);
        }
    }
    wall.fill([-3, 4, 1], [3, 4, 1], `${style.wood}_slab[type=top]`);
}
