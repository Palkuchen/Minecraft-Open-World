import { INN } from "./inn-plan.js";
import { fullBlock } from "../../kit/styles.js";
import { put, woodpile } from "./pieces.js";

const { back } = INN;
const DOOR = -3;

/** The back faces the town wall: door, firewood under a roof, empty casks. Seen from the yard. */
export function buildInnYard(frame, { wood, frame: post }) {
    frame.set(DOOR, 0, back, "polished_andesite");
    frame.set(DOOR, 1, back, `${wood}_door[facing=south,half=lower]`);
    frame.set(DOOR, 2, back, `${wood}_door[facing=south,half=upper]`);
    const yard = frame.facing("north", [0, 0, back]);
    const door = -DOOR;
    for (let x = door - 1; x <= door + 1; x++) {
        yard.set(x, 3, 1, `${wood}_stairs[facing=north]`);
    }
    yard.set(door - 1, 2, 1, "lantern[hanging=true]");
    buildWoodshed(yard, { wood, post });
    put(yard, [
        [-1, 1, 1, "barrel[facing=south]"],
        [0, 1, 1, "barrel[facing=south]"],
        [-1, 2, 1, "barrel[facing=up]"],
        [-2, 1, 1, "barrel[facing=up]"],
        [-2, 2, 1, "potted_fern"],
        [-9, 1, 1, "composter[level=0]"],
        [-10, 1, 1, "barrel[facing=up]"],
        [-10, 2, 1, "lantern"],
        [-6, 1, 1, "water_cauldron[level=3]"],
        [-7, 1, 1, "spruce_stairs[facing=north]"],
        [11, 1, 2, "stripped_spruce_log[axis=y]"],
    ]);
    return [{ name: "yard behind the back door", at: [DOOR, 1, back - 2] }, { name: "back door, inside", at: [DOOR, 1, back + 1] }];
}

function buildWoodshed(yard, { wood, post }) {
    const [from, to] = [6, 10];
    woodpile(yard, [from + 1, 1, 1], to - from - 1, 2);
    for (const x of [from, to]) {
        yard.fill([x, 1, 2], [x, 2, 2], `${wood}_fence`);
        yard.fill([x, 1, 1], [x, 2, 1], `${post}[axis=y]`);
    }
    for (let x = from; x <= to; x++) {
        yard.set(x, 3, 1, fullBlock(wood));
        yard.set(x, 3, 2, `${wood}_stairs[facing=north]`);
    }
}
