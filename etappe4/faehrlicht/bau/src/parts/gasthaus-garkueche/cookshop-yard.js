import { put, woodpile } from "./pieces.js";

const BACK = -12;
const DOOR = 4;

export function buildCookshopYard(frame, { wood, frame: post }) {
    const yard = frame.facing("north", [0, 0, BACK]);
    const door = -DOOR;
    put(yard, [
        [door, 0, 0, "polished_andesite"],
        [door, 1, 0, `${wood}_door[facing=north,half=lower]`],
        [door, 2, 0, `${wood}_door[facing=north,half=upper]`],
        [door - 1, 3, 1, `${wood}_stairs[facing=north]`],
        [door, 3, 1, `${wood}_stairs[facing=north]`],
        [door + 1, 3, 1, `${wood}_stairs[facing=north]`],
        [door + 1, 2, 1, "lantern[hanging=true]"],
        [2, 1, 1, "barrel[facing=south]"],
        [2, 2, 1, "barrel[facing=up]"],
        [3, 1, 1, "barrel[facing=up]"],
        [3, 2, 1, "lantern"],
        [5, 1, 1, "composter[level=0]"],
    ]);
    buildFlue(yard);
    woodpile(yard, [-2, 1, 2], 3, 2);
    for (const x of [-3, 1]) {
        yard.fill([x, 1, 2], [x, 2, 2], `${post}[axis=y]`);
    }
    for (let x = -3; x <= 1; x++) {
        yard.set(x, 3, 2, `${wood}_stairs[facing=north]`);
    }
    return [{ name: "yard", at: [DOOR, 1, BACK - 2] }, { name: "back door", at: [DOOR, 1, BACK + 1] }];
}

/** The back of the range shows as a breast of brick. */
function buildFlue(yard) {
    yard.fill([-2, 1, 0], [3, 4, 0], "bricks");
    yard.fill([-2, 1, 1], [0, 3, 1], "bricks");
}
