import { hangLamps, layRug, lightHearth, put, setBed } from "./pieces.js";

/** Pots everywhere, a bench to plant them and a door into the glasshouse. */
export function furnishGardener(h) {
    const { frame } = h;
    lightHearth(h);
    put(frame, 0, [
        [4, 1, -2, "moss_block"], [4, 2, -2, "flowering_azalea"], [3, 1, -2, "moss_block"], [3, 2, -2, "fern"],
        [4, 1, -6, "composter[level=6]"], [4, 1, -7, "moss_block"], [4, 2, -7, "azalea"],
        [3, 1, -7, "spruce_slab[type=top]"], [2, 1, -7, "spruce_slab[type=top]"], [1, 1, -7, "spruce_slab[type=top]"], [0, 1, -7, "barrel[facing=south]"],
        [3, 2, -7, "potted_cornflower"], [2, 2, -7, "flower_pot"], [1, 2, -7, "potted_allium"], [0, 2, -7, "waxed_copper_lantern"],
        [1, 1, -5, "oak_stairs[facing=south]"],
        [-1, 3, -7, "spruce_slab[type=top]"], [0, 3, -7, "spruce_slab[type=top]"], [-1, 4, -7, "potted_fern"], [0, 4, -7, "potted_azure_bluet"],
        [-4, 1, -2, "water_cauldron[level=3]"], [-3, 1, -2, "barrel[facing=up]"], [-3, 2, -2, "melon"],
        [-2, 1, -3, "oak_fence"], [-2, 2, -3, "oak_pressure_plate"], [-2, 1, -4, "oak_stairs[facing=north]"],
    ]);
    setBed(frame, 0, [-4, -7], "east", "oak", "lime");
    hangLamps(h, [-2, 2], [-3, -6]);
    for (const [x, z] of [[-2, -4], [2, -4], [2, -2], [-2, -2]]) {
        frame.setIfAir(x, h.eaves - 2, z, "hanging_roots");
    }
    layRug(frame, 0, [-1, -5], [2, -3], "lime", "green");
    return [{ name: "room with the plant bench", at: [0, 1, -4] }];
}
