import { bed } from "../../kit/furniture.js";
import { INN } from "./inn-plan.js";
import { hangLantern, put } from "./pieces.js";

const { half, back, middle, upper, eaves, partition } = INN;
const FLOOR = upper + 1;
const FRONT_DOOR = -4;
const BACK_DOOR = -10;

/** Each room lies behind its door in the gallery and has its own color, floor and way of life. */
export function furnishGuestRooms(frame, style) {
    for (const side of [-1, 1]) {
        frame.fill([side * (partition + 1), FLOOR, middle], [side * (half - 1), eaves - 1, middle], (x, y) => (y === FLOOR ? "stripped_spruce_log[axis=x]" : "smooth_sandstone"));
        for (const z of [FRONT_DOOR, BACK_DOOR]) {
            const into = side < 0 ? "west" : "east";
            frame.set(side * partition, FLOOR, z, `${style.wood}_door[facing=${into},half=lower]`);
            frame.set(side * partition, FLOOR + 1, z, `${style.wood}_door[facing=${into},half=upper]`);
        }
    }
    const rooms = [furnishCaptain, furnishHearthRoom, furnishFamily, furnishGarden];
    return rooms.map((furnish) => furnish(frame, style));
}

function layRug(frame, [x0, z0], [x1, z1], color) {
    for (let x = x0; x <= x1; x++) {
        for (let z = z0; z <= z1; z++) {
            frame.setIfAir(x, FLOOR, z, `${color}_carpet`);
        }
    }
}

const plan = (frame, floor = upper) => frame.facing("south", [0, floor, 0]);

/** South front: blue, a chart on the table and the bay window as lookout. */
function furnishCaptain(frame) {
    bed(plan(frame).facing("south", [-11, 0, -6]), "dark_oak", "blue");
    put(frame, [
        [-10, FLOOR, -6, "barrel[facing=south]"],
        [-10, FLOOR + 1, -6, "candle[candles=3,lit=true]"],
        [-9, FLOOR, -6, "bookshelf"],
        [-9, FLOOR + 1, -6, "bookshelf"],
        [-8, FLOOR, -6, "bookshelf"],
        [-8, FLOOR + 1, -6, "potted_fern"],
        [-11, FLOOR, -1, "cartography_table"],
        [-11, FLOOR + 1, -1, "light_blue_carpet"],
        [-8, FLOOR, -1, "lectern[facing=north]"],
    ]);
    hangLantern(frame, [-9, eaves, -4]);
    layRug(frame, [-10, -5], [-9, -2], "blue");
    return { name: "guest room of the captain", at: [-9, FLOOR, -3] };
}

/** South back: the flue of the hearth warms it. An armchair instead of a second bed. */
function furnishHearthRoom(frame) {
    frame.fill([-11, FLOOR, -11], [-11, eaves - 1, -9], "bricks");
    frame.set(-11, FLOOR + 1, -10, "air");
    frame.set(-11, FLOOR + 1, -10, "candle[candles=4,lit=true]");
    frame.set(-11, FLOOR + 2, -10, "brick_stairs[facing=west,half=top]");
    bed(plan(frame).facing("east", [-11, 0, -13]), "spruce", "orange");
    put(frame, [
        [-11, FLOOR, -8, "spruce_stairs[facing=west]"],
        [-10, FLOOR, -8, "barrel[facing=up]"],
        [-10, FLOOR + 1, -8, "water_cauldron[level=1]"],
        [-8, FLOOR, -8, "barrel[facing=north]"],
        [-8, FLOOR + 1, -8, "potted_flowering_azalea_bush"],
    ]);
    hangLantern(frame, [-9, eaves, -11]);
    layRug(frame, [-10, -12], [-9, -9], "orange");
    return { name: "guest room at the flue", at: [-9, FLOOR, -10] };
}

/** North front: two beds for a family, a toy boat and a play table in the bay window. */
function furnishFamily(frame) {
    bed(plan(frame).facing("south", [11, 0, -6]), "oak", "yellow");
    bed(plan(frame).facing("south", [9, 0, -6]), "oak", "white");
    put(frame, [
        [10, FLOOR, -6, "barrel[facing=south]"],
        [10, FLOOR + 1, -6, "candle[candles=2,lit=true]"],
        [8, FLOOR, -6, "barrel[facing=up]"],
        [8, FLOOR + 1, -6, "potted_oxeye_daisy"],
        [11, FLOOR, -1, "spruce_stairs[facing=east]"],
        [8, FLOOR, -1, "barrel[facing=north]"],
        [8, FLOOR + 1, -1, "potted_cornflower"],
    ]);
    hangLantern(frame, [9, eaves, -3]);
    layRug(frame, [8, -2], [10, -1], "yellow");
    return { name: "guest room of the family", at: [8, FLOOR, -4] };
}

/** North back: green, full of plants, with a desk below the window to the yard. */
function furnishGarden(frame) {
    bed(plan(frame).facing("west", [11, 0, -8]), "birch", "lime");
    put(frame, [
        [11, FLOOR, -13, "moss_block"],
        [11, FLOOR + 1, -13, "azalea"],
        [8, FLOOR, -13, "moss_block"],
        [8, FLOOR + 1, -13, "fern"],
        [9, FLOOR, -13, "birch_slab[type=top]"],
        [10, FLOOR, -13, "birch_slab[type=top]"],
        [9, FLOOR + 1, -13, "candle[candles=3,lit=true]"],
        [10, FLOOR + 1, -13, "potted_azalea_bush"],
        [9, FLOOR, -12, "birch_stairs[facing=south]"],
        [11, FLOOR, -9, "barrel[facing=up]"],
        [11, FLOOR + 1, -9, "potted_fern"],
        [11, eaves - 1, -12, "hanging_roots"],
        [8, eaves - 1, -12, "hanging_roots"],
    ]);
    hangLantern(frame, [9, eaves, -10]);
    layRug(frame, [9, -12], [10, -9], "green");
    return { name: "guest room of the garden", at: [9, FLOOR, -10] };
}
