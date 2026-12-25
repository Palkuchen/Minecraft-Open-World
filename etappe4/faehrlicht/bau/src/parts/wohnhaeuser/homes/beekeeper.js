import { hangLamps, layRug, lightHearth, put, setBed } from "./pieces.js";

/** Honey and wax: combs on the shelves, candles in every size and a kettle for the wax. */
export function furnishBeekeeper(h) {
    const { frame } = h;
    lightHearth(h);
    put(frame, 0, [
        [4, 1, -2, "honeycomb_block"], [4, 2, -2, "yellow_candle[candles=4,lit=true]"], [3, 1, -2, "barrel[facing=up]"], [2, 1, -2, "barrel[facing=north]"], [3, 2, -2, "potted_oxeye_daisy"],
        [4, 1, -3, "birch_slab[type=top]"], [4, 2, -3, "candle[candles=3,lit=true]"], [4, 1, -4, "birch_slab[type=top]"], [4, 2, -4, "yellow_candle[candles=2,lit=true]"], [4, 1, -5, "birch_slab[type=top]"], [4, 2, -5, "orange_candle[candles=4,lit=true]"],
        [3, 1, -4, "oak_stairs[facing=west]"],
        [4, 1, -6, "honeycomb_block"], [4, 2, -6, "honeycomb_block"], [4, 1, -7, "barrel[facing=up]"], [4, 2, -7, "barrel[facing=south]"], [4, 3, -7, "lantern"],
        [3, 1, -7, "honeycomb_block"], [2, 1, -7, "campfire[lit=true]"], [2, 2, -7, "cauldron"], [1, 1, -7, "stone_bricks"], [1, 2, -7, "yellow_candle[candles=3,lit=true]"],
        [0, 1, -7, "bookshelf"], [0, 2, -7, "potted_dandelion"],
        [-4, 1, -2, "water_cauldron[level=2]"], [-3, 1, -2, "barrel[facing=up]"], [-3, 2, -2, "heavy_weighted_pressure_plate"],
        [-2, 1, -3, "birch_fence"], [-2, 2, -3, "birch_pressure_plate"], [-2, 1, -4, "oak_stairs[facing=north]"],
    ]);
    setBed(frame, 0, [-4, -7], "east", "birch", "yellow");
    hangLamps(h, [-2, 2], [-3, -6]);
    layRug(frame, 0, [-1, -5], [1, -3], "yellow", "orange");
    return [{ name: "wax room", at: [0, 1, -4] }];
}
