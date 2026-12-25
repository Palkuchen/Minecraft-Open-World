/** The whole country as a relief at waist height. West lies at the back, so the map has the same bearings as the world. */
const WEST = -10;
const EAST = -3;
const SOUTH = 3;
const NORTH = 8;

/** Rows run from west to east, letters from south to north. */
const COUNTRY = [
    "vVvvVv",
    "vvhHhv",
    "~fhHfv",
    "~fFhMw",
    "~Fg.wm",
    "~sg.s~",
    "~sCLc~",
    "~~cp~~",
];

const GROUND = {
    "~": ["dark_prismarine"],
    w: ["prismarine"],
    s: ["smooth_sandstone"],
    g: ["grass_block"],
    ".": ["packed_mud"],
    f: ["moss_block", "green_candle[candles=4]"],
    F: ["moss_block", "green_candle[candles=3]"],
    m: ["mud", "leaf_litter[segment_amount=3]"],
    M: ["mud", "dead_bush"],
    h: ["moss_block", "mossy_cobblestone_slab"],
    H: ["stone", "andesite", "calcite_slab"],
    C: ["smooth_sandstone", "stone_brick_slab"],
    c: ["smooth_sandstone", "candle[candles=4]"],
    L: ["stone_bricks", "diorite_wall", "end_rod[facing=up]"],
    p: ["dark_prismarine", "spruce_trapdoor[facing=east]"],
    /** Lands nobody has opened yet lie under a cloth. */
    v: ["light_gray_wool"],
    V: ["light_gray_wool", "light_gray_wool_slab"],
};

export function layRelief(frame) {
    COUNTRY.forEach((row, line) => {
        [...row].forEach((letter, column) => {
            GROUND[letter].forEach((state, layer) => {
                frame.set(SOUTH + column, 1 + layer, WEST + line, state);
            });
        });
    });
    for (let z = WEST; z <= EAST; z++) {
        frame.set(SOUTH - 1, 1, z, "spruce_trapdoor[facing=west,open=true]");
        frame.set(NORTH + 1, 1, z, "spruce_trapdoor[facing=east,open=true]");
    }
    for (let x = SOUTH; x <= NORTH; x++) {
        frame.set(x, 1, WEST - 1, "spruce_trapdoor[facing=north,open=true]");
        frame.set(x, 1, EAST + 1, "spruce_trapdoor[facing=south,open=true]");
    }
}
