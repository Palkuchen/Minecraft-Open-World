import { hangLamps, layRug, lightHearth, put, setBed } from "./pieces.js";

/** A great sheet lies on the table in the light of the gable window, finished charts wait in the shelves. */
export function furnishMapmaker(h) {
    const { frame } = h;
    lightHearth(h);
    for (const [x, z, paper] of [[0, -5, "light_blue"], [1, -5, "white"], [0, -4, "light_blue"], [1, -4, "lime"]]) {
        frame.set(x, 1, z, x === 0 ? "dark_oak_slab[type=top]" : "dark_oak_planks");
        frame.set(x, 2, z, `${paper}_carpet`);
    }
    put(frame, 0, [
        [0, 1, -6, "spruce_stairs[facing=north]"],
        [2, 1, -2, "cartography_table"], [3, 1, -2, "barrel[facing=up]"], [3, 2, -2, "candle[candles=3,lit=true]"],
        [-3, 1, -2, "spruce_fence"], [-3, 2, -2, "prismarine"], [-2, 1, -2, "barrel[facing=up]"],
        [-3, 1, -6, "bookshelf"], [-3, 2, -6, "bookshelf"], [-3, 3, -6, "potted_fern"],
        [-3, 1, -7, "bookshelf"], [-3, 2, -7, "bookshelf"], [-3, 3, -7, "bookshelf"],
        [-2, 1, -7, "barrel[facing=south]"], [-1, 1, -7, "bookshelf"], [-1, 2, -7, "bookshelf"], [0, 1, -7, "bookshelf"], [0, 2, -7, "bookshelf"], [1, 1, -7, "bookshelf"], [1, 2, -7, "bookshelf"],
        [-1, 3, -7, "candle[candles=3,lit=true]"], [1, 3, -7, "potted_cornflower"], [0, 3, -7, "bookshelf"],
        [2, 1, -7, "barrel[facing=up]"], [2, 2, -7, "potted_oxeye_daisy"],
    ]);
    setBed(frame, 0, [3, -7], "south", "spruce", "light_blue");
    hangLamps(h, [-1, 1], [-3, -6]);
    layRug(frame, 0, [-2, -5], [-1, -3], "light_blue", "light_blue");
    return [{ name: "drawing room", at: [-1, 1, -4] }];
}
