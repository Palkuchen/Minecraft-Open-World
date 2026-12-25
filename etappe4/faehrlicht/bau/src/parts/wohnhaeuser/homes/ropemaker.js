import { UPPER, buildStair, hangFloorLamps, hangLamps, layRug, lightHearth, put, setBed } from "./pieces.js";

/** Below she twists ropes, above she lives behind the bay window. */
export function furnishRopemaker(h) {
    const { frame } = h;
    lightHearth(h);
    buildStair(h);
    put(frame, 0, [
        [3, 1, -2, "hay_block[axis=y]"], [3, 2, -2, "brown_carpet"],
        [2, 1, -2, "hay_block[axis=y]"],
        [3, 1, -3, "stripped_spruce_log[axis=y]"], [3, 2, -3, "grindstone[face=floor,facing=west]"],
        [3, 2, -4, "iron_chain[axis=z]"], [3, 2, -5, "iron_chain[axis=z]"],
        [3, 1, -4, "spruce_slab[type=top]"], [3, 1, -5, "spruce_slab[type=top]"],
        [3, 1, -6, "stripped_spruce_log[axis=y]"], [3, 2, -6, "grindstone[face=floor,facing=west]"],
        [3, 1, -7, "hay_block[axis=y]"], [3, 2, -7, "hay_block[axis=y]"], [3, 3, -7, "brown_carpet"],
        [2, 1, -7, "hay_block[axis=y]"], [2, 2, -7, "brown_carpet"],
        [-3, 1, -2, "water_cauldron[level=2]"],
        [-2, 1, -2, "barrel[facing=up]"], [-2, 2, -2, "candle[candles=3,lit=true]"],
        [-3, 1, -6, "smoker[facing=east,lit=true]"], [-3, 2, -6, "potted_fern"],
        [-1, 1, -5, "spruce_fence"], [-1, 2, -5, "spruce_pressure_plate"],
        [-1, 1, -4, "oak_stairs[facing=south]"],
    ]);
    hangFloorLamps(h, [[1, -3], [1, -6], [-1, -3]]);
    layRug(frame, 0, [0, -5], [1, -3], "yellow", "brown");
    setBed(frame, UPPER, [3, -7], "south", "spruce", "yellow");
    put(frame, UPPER, [
        [2, 1, -7, "barrel[facing=up]"], [2, 2, -7, "candle[candles=2,lit=true]"],
        [3, 1, -1, "bookshelf"], [3, 2, -1, "bookshelf"], [3, 3, -1, "potted_azalea_bush"],
        [-1, 2, 0, "yellow_carpet"], [0, 2, 0, "white_carpet"], [1, 2, 0, "yellow_carpet"],
        [-3, 1, -1, "loom[facing=east]"], [-3, 1, -2, "yellow_wool"], [-3, 2, -2, "white_carpet"],
        [-3, 1, -3, "barrel[facing=east]"], [-3, 2, -3, "potted_oxeye_daisy"],
    ]);
    hangLamps(h, [-1, 1], [-2, -5]);
    layRug(frame, UPPER, [-1, -4], [1, -2], "white", "yellow");
    return [{ name: "rope workshop", at: [0, 1, -4] }, { name: "room upstairs", at: [0, UPPER + 1, -3] }];
}
