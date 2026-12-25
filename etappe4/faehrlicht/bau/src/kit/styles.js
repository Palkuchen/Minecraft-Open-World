/** The four looks of the town. `shade` is a second tone for the strakes of a hull. */
export const STYLES = [
    { wall: ["white_terracotta", "calcite", "white_terracotta"], frame: "stripped_spruce_log", wood: "spruce", roof: "acacia", shade: "spruce", tiles: "waxed_cut_copper", keel: "stripped_oak_log" },
    { wall: ["smooth_sandstone", "smooth_sandstone", "cut_sandstone"], frame: "stripped_dark_oak_log", wood: "dark_oak", roof: "dark_oak", shade: "spruce", tiles: "dark_oak", keel: "stripped_spruce_log" },
    { wall: ["calcite", "calcite", "white_terracotta"], frame: "stripped_spruce_log", wood: "spruce", roof: "spruce", shade: "dark_oak", tiles: "spruce", keel: "stripped_oak_log" },
    { wall: ["yellow_terracotta"], frame: "stripped_dark_oak_log", wood: "dark_oak", roof: "spruce", shade: "dark_oak", tiles: "deepslate_tile", keel: "stripped_oak_log" },
];

const BLOCK_OF = { deepslate_tile: "deepslate_tiles", stone_brick: "stone_bricks", tuff_brick: "tuff_bricks", waxed_cut_copper: "waxed_cut_copper" };

/** The full block that belongs to `NAME_stairs` and `NAME_slab`. */
export function fullBlock(name) {
    return BLOCK_OF[name] ?? `${name}_planks`;
}
