import { pick } from "../../kit/walls.js";
import { put } from "../gasthaus-garkueche/pieces.js";
import { PILOT } from "./pilot-plan.js";

const { back, backDoor } = PILOT;
const STACK = { x: -7, top: 18 };
const SEED = 83;

/** The rear seen from the town wall: chimney, back door, oars and buoys of the pilot boats. */
export function buildPilotYard(frame, style) {
    const yard = frame.facing("north", [0, 0, back]);
    buildBackDoor(frame, yard, style);
    buildStack(yard);
    storeBoatGear(yard, style);
    return [{ name: "yard behind the back door", at: [backDoor, 1, back - 2] }];
}

function buildBackDoor(frame, yard, { wood }) {
    const x = -backDoor;
    frame.set(backDoor, 0, back, "polished_andesite");
    frame.set(backDoor, 1, back, `${wood}_door[facing=south,half=lower]`);
    frame.set(backDoor, 2, back, `${wood}_door[facing=south,half=upper]`);
    frame.set(backDoor, 3, back, `${wood}_planks`);
    for (let side = x - 1; side <= x + 1; side++) {
        yard.set(side, 3, 1, `${wood}_stairs[facing=north]`);
    }
    yard.set(x - 1, 2, 1, "lantern[hanging=true]");
}

/** Wide at the hearth, slimmer above the ceiling of the hall, with a stone cap. */
function buildStack(yard) {
    const { x, top } = STACK;
    const brick = (px, y) => pick(["bricks", "bricks", "granite", "bricks"], px, y, SEED);
    yard.fill([x - 1, 1, 1], [x + 1, 4, 1], brick);
    yard.set(x - 1, 5, 1, "bricks");
    yard.set(x + 1, 5, 1, "brick_stairs[facing=west]");
    yard.fill([x - 1, 6, 1], [x, top, 1], brick);
    yard.set(x, 5, 1, "bricks");
    for (const side of [x - 1, x]) {
        yard.set(side, 1, 1, "stone_bricks");
        yard.set(side, top - 1, 2, "stone_brick_stairs[facing=north,half=top]");
        yard.set(side, top, 1, "stone_bricks");
        yard.set(side, top, 2, "stone_brick_slab");
    }
    yard.set(x - 2, top, 1, "stone_brick_stairs[facing=east,half=top]");
    yard.set(x + 1, top, 1, "stone_brick_stairs[facing=west,half=top]");
    yard.set(x - 1, top + 1, 1, "stone_brick_wall");
    yard.set(x, top + 1, 1, "campfire[lit=true]");
}

function storeBoatGear(yard, { wood, frame: post }) {
    for (const x of [-3, 2]) {
        yard.fill([x, 1, 2], [x, 2, 2], `${wood}_fence`);
        yard.set(x, 3, 1, `${post}[axis=z]`);
    }
    for (let x = -4; x <= 3; x++) {
        yard.set(x, 3, 2, "spruce_slab[type=top]");
        yard.setIfAir(x, 3, 1, "spruce_slab[type=top]");
        yard.set(x, 4, 1, "spruce_slab");
    }
    put(yard, [
        [-2, 1, 1, "stripped_oak_log[axis=x]"],
        [-1, 1, 1, "stripped_oak_log[axis=x]"],
        [0, 1, 1, "stripped_spruce_log[axis=x]"],
        [1, 1, 1, "barrel[facing=up]"],
        [-2, 2, 1, "orange_wool"],
        [-1, 2, 1, "white_wool_slab"],
        [1, 2, 1, "lantern"],
        [2, 1, 1, "barrel[facing=south]"],
        [2, 2, 1, "barrel[facing=south]"],
        [9, 1, 1, "water_cauldron[level=3]"],
        [8, 1, 1, "barrel[facing=up]"],
        [8, 2, 1, "potted_oxeye_daisy"],
        [-9, 1, 1, "barrel[facing=up]"],
        [-9, 2, 1, "lantern"],
    ]);
}
