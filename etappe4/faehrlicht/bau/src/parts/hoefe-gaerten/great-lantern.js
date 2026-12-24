const LIGHT = "ochre_froglight";

/** A warm lantern as tall as a person, on a bracket at a wall. The wall stands at local z = 0. */
export function buildGreatLantern(frame) {
    frame.set(0, 0, 1, "waxed_cut_copper");
    for (const x of [-1, 1]) {
        frame.set(x, 0, 1, `waxed_cut_copper_stairs[facing=${x > 0 ? "west" : "east"},half=top]`);
        frame.fill([x, 1, 1], [x, 2, 1], "yellow_stained_glass_pane");
        frame.set(x, 3, 1, `waxed_cut_copper_stairs[facing=${x > 0 ? "west" : "east"}]`);
        frame.set(x, 0, 2, "waxed_cut_copper_slab[type=top]");
        frame.set(x, 3, 2, "waxed_cut_copper_slab");
    }
    frame.fill([0, 1, 1], [0, 2, 1], LIGHT);
    frame.fill([0, 1, 2], [0, 2, 2], "yellow_stained_glass_pane");
    frame.set(0, 0, 2, "waxed_cut_copper_stairs[facing=north,half=top]");
    frame.set(0, 3, 2, "waxed_cut_copper_stairs[facing=north]");
    frame.set(0, 3, 1, "waxed_cut_copper");
    frame.set(0, 4, 1, "waxed_cut_copper_slab");
    frame.set(0, -1, 1, "polished_tuff_stairs[facing=north,half=top]");
}
