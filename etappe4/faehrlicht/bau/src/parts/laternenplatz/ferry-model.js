const HALF_LENGTH = 2;

/** The ferry in small, afloat in a stone basin. */
export function buildFerryModel(canvas, { x, y, z }) {
    const [length, width] = [HALF_LENGTH + 1, 2];
    canvas.fill([x - length, y, z - width], [x + length, y, z + width], "polished_tuff");
    for (const side of [-1, 1]) {
        canvas.fill([x - length + 1, y, z + side * width], [x + length - 1, y, z + side * width], "chiseled_tuff_bricks");
    }
    canvas.fill([x - HALF_LENGTH, y, z - 1], [x + HALF_LENGTH, y, z + 1], "water");
    const deck = y + 1;
    canvas.fill([x - 1, deck, z], [x + 1, deck, z], "spruce_planks");
    canvas.set(x + 2, deck, z, "spruce_stairs[facing=west,half=top]");
    canvas.set(x - 2, deck, z, "spruce_stairs[facing=east,half=top]");
    for (const [side, facing] of [[-1, "north"], [1, "south"]]) {
        canvas.fill([x - 1, deck, z + side], [x + 1, deck, z + side], `spruce_trapdoor[facing=${facing},half=bottom,open=true]`);
    }
    canvas.fill([x, deck + 1, z], [x, deck + 3, z], "dark_oak_fence");
    canvas.fill([x - 2, deck + 2, z], [x - 1, deck + 2, z], "white_wool");
    canvas.set(x - 1, deck + 3, z, "white_wool");
    canvas.set(x - 1, deck + 1, z, "spruce_slab");
    canvas.set(x + 1, deck + 1, z, "lantern");
}
