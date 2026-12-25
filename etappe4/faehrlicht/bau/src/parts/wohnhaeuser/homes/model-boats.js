import { hangLamps, layRug, lightHearth, put, setBed, setModelBoat } from "./pieces.js";

/** A builder of small boats: one is on the bench, one is finished and one hangs from the roof. */
export function furnishModelBoats(h) {
    const { frame, eaves } = h;
    lightHearth(h);
    put(frame, 0, [
        [0, 1, -7, "barrel[facing=south]"], [1, 1, -7, "spruce_slab[type=top]"], [2, 1, -7, "spruce_slab[type=top]"], [3, 1, -7, "spruce_slab[type=top]"],
        [4, 1, -7, "smithing_table"], [4, 2, -7, "candle[candles=3,lit=true]"], [0, 2, -7, "waxed_copper_lantern"],
        [2, 1, -5, "oak_stairs[facing=south]"],
        [4, 1, -6, "stripped_oak_log[axis=z]"], [4, 1, -5, "stripped_oak_log[axis=z]"], [4, 2, -5, "stripped_spruce_log[axis=z]"], [4, 1, -4, "crafting_table"],
        [4, 1, -2, "barrel[facing=up]"], [4, 2, -2, "potted_fern"], [2, 1, -2, "barrel[facing=up]"], [3, 1, -2, "white_wool"],
        [-4, 1, -2, "water_cauldron[level=2]"], [-3, 1, -2, "bookshelf"], [-2, 1, -2, "bookshelf"],
        [-2, 1, -5, "oak_fence"], [-2, 2, -5, "oak_pressure_plate"], [-2, 1, -4, "spruce_stairs[facing=south]"],
    ]);
    setBed(frame, 0, [-4, -7], "east", "spruce", "orange");
    setModelBoat(frame, [2, 2, -7], { hull: "spruce", deck: "oak", sail: "white" });
    hangLamps(h, [-2, 1], [-3, -6]);
    frame.fill([3, eaves - 1, -7], [3, eaves - 1, -1], `${h.style.frame}[axis=z]`);
    setModelBoat(frame, [3, eaves, -4], { hull: "oak", deck: "birch", sail: "orange" });
    layRug(frame, 0, [-1, -5], [1, -3], "white", "orange");
    return [{ name: "workshop", at: [0, 1, -4] }];
}
