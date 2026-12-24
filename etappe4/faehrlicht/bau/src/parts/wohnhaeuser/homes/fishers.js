import { UPPER, buildStair, hangFloorLamps, hangLamps, layRug, lightHearth, put, setBed } from "./pieces.js";

/** A family of four: one table for all of them, fish in barrels and small beds under the roof. */
export function furnishFishers(h) {
    const { frame } = h;
    lightHearth(h);
    buildStair(h);
    put(frame, 0, [
        [-3, 1, -2, "water_cauldron[level=3]"],
        [-2, 1, -2, "barrel[facing=up]"], [-2, 2, -2, "heavy_weighted_pressure_plate"],
        [-3, 1, -6, "smoker[facing=east,lit=true]"], [-3, 2, -6, "dried_kelp_block"],
        [2, 1, -4, "spruce_slab[type=top]"], [2, 1, -5, "spruce_slab[type=top]"],
        [2, 2, -4, "candle[candles=3,lit=true]"], [2, 2, -5, "potted_cornflower"],
        [3, 1, -4, "oak_stairs[facing=east]"], [3, 1, -5, "oak_stairs[facing=east]"],
        [2, 1, -3, "oak_stairs[facing=south]"], [2, 1, -6, "oak_stairs[facing=north]"],
        [3, 1, -2, "barrel[facing=up]"], [3, 2, -2, "barrel[facing=west]"], [2, 1, -2, "barrel[facing=north]"], [3, 3, -2, "lantern"],
        [3, 1, -7, "barrel[facing=up]"], [3, 2, -7, "dried_kelp_block"], [2, 1, -7, "composter[level=0]"],
        [3, 3, -4, "cobweb"], [3, 3, -5, "cobweb"],
    ]);
    hangFloorLamps(h, [[1, -5], [-1, -3]]);
    layRug(frame, 0, [-1, -5], [0, -3], "light_blue", "light_blue");
    setBed(frame, UPPER, [3, -7], "south", "oak", "light_blue");
    setBed(frame, UPPER, [2, -7], "south", "oak", "light_blue");
    setBed(frame, UPPER, [-3, -1], "north", "oak", "orange");
    frame.set(-3, UPPER + 1, -4, "bricks");
    setBed(frame, UPPER, [3, -1], "west", "oak", "white");
    put(frame, UPPER, [
        [3, 1, -3, "barrel[facing=up]"], [3, 2, -3, "candle[candles=2,lit=true]"],
        [-2, 1, -1, "barrel[facing=up]"], [-2, 2, -1, "potted_fern"],
    ]);
    hangLamps(h, [-1, 1], [-3, -5]);
    layRug(frame, UPPER, [-1, -4], [1, -3], "white", "light_blue");
    return [{ name: "kitchen", at: [0, 1, -4] }, { name: "bedroom of the family", at: [0, UPPER + 1, -3] }];
}
