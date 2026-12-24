import { hangLamps, layRug, lightHearth, put, setBed } from "./pieces.js";

/** A piano at the back wall, a harp at the window and drums beside the door. */
export function furnishMusician(h) {
    const { frame } = h;
    lightHearth(h);
    for (const x of [-1, 0, 1]) {
        put(frame, 0, [[x, 1, -7, "dark_oak_planks"], [x, 2, -7, "dark_oak_planks"], [x, 1, -6, "polished_blackstone_slab[type=top]"], [x, 2, -6, "white_carpet"]]);
    }
    put(frame, 0, [
        [-1, 3, -7, "candle[candles=3,lit=true]"], [1, 3, -7, "potted_allium"],
        [0, 1, -5, "dark_oak_stairs[facing=south]"],
        [2, 1, -2, "stripped_birch_log[axis=y]"], [2, 2, -2, "iron_chain"], [2, 3, -2, "birch_stairs[facing=east,half=top]"],
        [3, 1, -2, "stripped_birch_log[axis=y]"], [3, 2, -2, "stripped_birch_log[axis=y]"], [3, 3, -2, "stripped_birch_log[axis=y]"],
        [-3, 1, -2, "note_block"], [-3, 2, -2, "white_carpet"], [-2, 1, -2, "barrel[facing=up]"], [-2, 2, -2, "white_carpet"],
        [-3, 1, -6, "bookshelf"], [-3, 2, -6, "bookshelf"], [-3, 1, -7, "bookshelf"], [-3, 2, -7, "bookshelf"], [-3, 3, -7, "potted_fern"], [-2, 1, -7, "jukebox"],
        [2, 1, -3, "lectern[facing=west]"],
        [2, 1, -7, "barrel[facing=up]"], [2, 2, -7, "candle[candles=2,lit=true]"],
    ]);
    setBed(frame, 0, [3, -7], "south", "birch", "yellow");
    hangLamps(h, [-1, 1], [-3, -6]);
    layRug(frame, 0, [-1, -5], [1, -3], "yellow", "orange");
    return [{ name: "music room", at: [0, 1, -3] }];
}
