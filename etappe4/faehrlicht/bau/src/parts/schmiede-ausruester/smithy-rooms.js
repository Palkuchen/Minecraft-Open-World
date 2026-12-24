import { bed, chair, shelf, table } from "../../kit/furniture.js";
import { CROSS_BEAM, EAVES, HALF, ROOM_WALL } from "./smithy-plan.js";

const WOOD = "spruce";
const WEST = -HALF + 1;
const LAMP_BEAM = EAVES;

/** The smith sleeps next to his forge. */
export function furnishChamber(frame) {
    bed(frame.facing("south", [WEST, 0, ROOM_WALL + 1]), WOOD, "orange");
    frame.set(WEST + 1, 1, ROOM_WALL + 1, "barrel[facing=south]");
    frame.set(WEST + 1, 2, ROOM_WALL + 1, "candle[candles=3,lit=true]");
    shelf(frame.facing("south", [WEST + 2, 0, ROOM_WALL + 1]), WOOD, 2, 3, ["potted_fern", "lantern"]);
    frame.fill([WEST + 4, 1, ROOM_WALL + 1], [WEST + 4, 3, ROOM_WALL + 1], "bookshelf");
    table(frame.facing("south", [WEST + 1, 0, -1]), "dark_oak");
    chair(frame.facing("south", [WEST, 0, -1]), WOOD, "west");
    chair(frame.facing("south", [WEST + 2, 0, -1]), WOOD, "east");
    frame.set(WEST, 1, -2, "barrel[facing=up]");
    frame.set(WEST, 2, -2, "lantern");
    hangLamp(frame, -4, -1, ROOM_WALL + 1);
}

/** Coal and ore in bins, tools for the yard beside the door. */
export function furnishStore(frame) {
    const back = -11;
    frame.fill([WEST, 1, back], [WEST + 1, 1, back + 1], "coal_block");
    frame.set(WEST, 2, back, "coal_block");
    frame.set(WEST + 2, 1, back, "raw_iron_block");
    frame.set(WEST + 2, 2, back, "deepslate_iron_ore");
    frame.set(WEST + 3, 1, back, "raw_copper_block");
    frame.set(WEST + 4, 1, back, "barrel[facing=up]");
    frame.set(WEST + 4, 2, back, "iron_block");
    frame.fill([WEST, 1, ROOM_WALL - 1], [WEST, 2, ROOM_WALL - 1], "barrel[facing=east]");
    frame.fill([WEST + 1, 1, ROOM_WALL - 1], [WEST + 2, 1, ROOM_WALL - 1], "stripped_oak_log[axis=z]");
    frame.set(WEST + 1, 2, ROOM_WALL - 1, "stripped_oak_log[axis=z]");
    hangLamp(frame, -4, ROOM_WALL - 1, back);
}

function hangLamp(frame, x, from, to) {
    frame.fill([x, LAMP_BEAM, from], [x, LAMP_BEAM, to], CROSS_BEAM);
    frame.set(x, LAMP_BEAM - 1, Math.round((from + to) / 2), "lantern[hanging=true]");
}
