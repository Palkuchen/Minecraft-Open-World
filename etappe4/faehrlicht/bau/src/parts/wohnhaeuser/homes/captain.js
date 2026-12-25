import { UPPER, buildStair, hangFloorLamps, hangLamps, layRug, lightHearth, put, setBed, setModelBoat } from "./pieces.js";

/** An old captain on land: books, sea charts and a telescope beside the door to the balcony. */
export function furnishCaptain(h) {
    const { frame } = h;
    lightHearth(h, "right");
    buildStair(h);
    put(frame, 0, [
        [3, 1, -5, "cyan_wool_stairs[facing=south]"], [3, 1, -3, "cyan_wool_stairs[facing=north]"],
        [5, 1, -2, "bookshelf"], [5, 2, -2, "potted_fern"], [5, 1, -6, "bookshelf"], [5, 2, -6, "bookshelf"], [5, 3, -6, "candle[candles=3,lit=true]"],
        [5, 1, -7, "bookshelf"], [5, 2, -7, "bookshelf"], [5, 3, -7, "bookshelf"], [4, 1, -7, "barrel[facing=south]"], [4, 2, -7, "waxed_copper_lantern"],
        [-5, 1, -2, "barrel[facing=up]"], [-5, 2, -2, "potted_blue_orchid"],
        [-5, 1, -3, "bookshelf"], [-5, 2, -3, "bookshelf"], [-5, 1, -4, "bookshelf"], [-5, 2, -4, "bookshelf"], [-5, 1, -5, "bookshelf"], [-5, 2, -5, "bookshelf"],
        [-5, 3, -3, "candle[candles=2,lit=true]"], [-5, 3, -5, "potted_fern"],
        [-5, 1, -6, "smoker[facing=east,lit=true]"], [-5, 1, -7, "water_cauldron[level=3]"], [-4, 1, -7, "barrel[facing=up]"], [-4, 2, -7, "heavy_weighted_pressure_plate"],
        [-3, 1, -3, "dark_oak_slab[type=top]"], [-3, 1, -4, "dark_oak_slab[type=top]"], [-2, 1, -3, "dark_oak_slab[type=top]"], [-2, 1, -4, "dark_oak_slab[type=top]"],
        [-3, 2, -3, "white_carpet"], [-2, 2, -3, "light_blue_carpet"], [-3, 2, -4, "lime_carpet"], [-2, 2, -4, "candle[candles=3,lit=true]"],
        [-3, 1, -2, "spruce_stairs[facing=south]"], [-2, 1, -5, "spruce_stairs[facing=north]"],
    ]);
    hangFloorLamps(h, [[-3, -5], [0, -3], [3, -4]]);
    layRug(frame, 0, [2, -6], [4, -2], "cyan", "white");
    setBed(frame, UPPER, [5, -7], "south", "dark_oak", "cyan");
    put(frame, UPPER, [
        [4, 1, -7, "barrel[facing=up]"], [4, 2, -7, "candle[candles=2,lit=true]"],
        [5, 1, -3, "bookshelf"], [5, 2, -3, "bookshelf"], [5, 3, -3, "potted_azure_bluet"],
        [5, 1, -1, "dark_oak_stairs[facing=east]"], [4, 1, -1, "dark_oak_fence"], [4, 2, -1, "dark_oak_pressure_plate"],
        [2, 1, -1, "dark_oak_fence"], [2, 2, -1, "waxed_lightning_rod[facing=south]"],
        [-5, 1, -1, "cartography_table"], [-5, 2, -1, "candle[candles=3,lit=true]"], [-4, 1, -1, "dark_oak_slab[type=top]"], [-3, 1, -1, "dark_oak_slab[type=top]"],
        [-4, 2, -1, "light_blue_carpet"], [-3, 2, -1, "white_carpet"], [-4, 1, -2, "spruce_stairs[facing=north]"],
        [-5, 1, -3, "barrel[facing=east]"], [-5, 2, -3, "barrel[facing=east]"],
        [-5, 1, -5, "dark_oak_slab[type=top]"], [-5, 1, -6, "dark_oak_slab[type=top]"], [-5, 1, -4, "dark_oak_slab[type=top]"],
    ]);
    setModelBoat(frame.facing("east", [-5, UPPER, -5]), [0, 2, 0], { hull: "dark_oak", deck: "spruce", sail: "white" });
    hangLamps(h, [-3, 0, 3], [-3, -5]);
    layRug(frame, UPPER, [-1, -5], [3, -3], "white", "cyan");
    return [{ name: "library", at: [0, 1, -4] }, { name: "chart room upstairs", at: [0, UPPER + 1, -4] }, { name: "balcony", at: [0, UPPER + 1, 1] }];
}
