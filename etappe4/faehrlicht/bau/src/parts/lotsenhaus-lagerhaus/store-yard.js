import { fullBlock } from "../../kit/styles.js";
import { put, woodpile } from "../gasthaus-garkueche/pieces.js";
import { STORE } from "./store-plan.js";

const { half, back, middle, backDoor } = STORE;

/** Behind the house: back door, empty crates under a roof. Beside it: planks for the shipyard. */
export function buildStoreYard(frame, style) {
    const yard = frame.facing("north", [0, 0, back]);
    buildBackDoor(frame, yard, style);
    buildShed(yard, style);
    stackPlanks(frame.facing("west", [-half, 0, middle]), style);
    return [{ name: "yard behind the back door", at: [backDoor, 1, back - 2] }];
}

function buildBackDoor(frame, yard, { wood }) {
    const x = -backDoor;
    frame.set(backDoor, 0, back, "polished_andesite");
    frame.set(backDoor, 1, back, `${wood}_door[facing=south,half=lower]`);
    frame.set(backDoor, 2, back, `${wood}_door[facing=south,half=upper]`);
    frame.set(backDoor, 3, back, fullBlock(wood));
    for (let side = x - 1; side <= x + 1; side++) {
        yard.set(side, 3, 1, `${wood}_stairs[facing=north]`);
    }
    yard.set(x + 1, 2, 1, "lantern[hanging=true]");
}

function buildShed(yard, { wood, frame: post }) {
    const [from, to] = [-4, 2];
    for (let x = from; x <= to; x++) {
        yard.set(x, 4, 1, fullBlock(wood));
        yard.set(x, 4, 2, `${wood}_stairs[facing=north]`);
    }
    for (const x of [from, to]) {
        yard.fill([x, 1, 2], [x, 3, 2], `${wood}_fence`);
        yard.fill([x, 1, 1], [x, 3, 1], `${post}[axis=y]`);
    }
    put(yard, [
        [-3, 1, 1, "barrel[facing=south]"],
        [-3, 2, 1, "barrel[facing=south]"],
        [-2, 1, 1, "barrel[facing=south]"],
        [-2, 2, 1, "barrel[facing=up]"],
        [-1, 1, 1, "composter[level=0]"],
        [0, 1, 1, "hay_block[axis=x]"],
        [0, 2, 1, "brown_wool"],
        [1, 1, 1, "barrel[facing=up]"],
        [1, 2, 1, "lantern"],
        [7, 1, 1, "water_cauldron[level=3]"],
        [8, 1, 1, "barrel[facing=up]"],
        [8, 2, 1, "potted_fern"],
        [-7, 1, 1, "barrel[facing=up]"],
        [-7, 2, 1, "lantern"],
        [-6, 1, 1, "spruce_stairs[facing=north]"],
    ]);
}

function stackPlanks(side, { wood }) {
    woodpile(side, [-1, 1, 1], 3, 2);
    for (let x = -2; x <= 2; x++) {
        side.set(x, 4, 1, `${wood}_stairs[facing=north]`);
    }
    put(side, [
        [-5, 1, 1, "barrel[facing=up]"],
        [-5, 2, 1, "potted_oxeye_daisy"],
        [4, 1, 1, "barrel[facing=south]"],
        [5, 1, 1, "barrel[facing=up]"],
        [5, 2, 1, "lantern"],
    ]);
}
