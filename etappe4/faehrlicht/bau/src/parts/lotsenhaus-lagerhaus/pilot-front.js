import { put } from "../gasthaus-garkueche/pieces.js";
import { COPPER, PILOT } from "./pilot-plan.js";

const { upper } = PILOT;
const ROSE_Y = 6;
const NEEDLE = "waxed_lightning_rod";
const HOOD = 3;

/** Door, compass rose above it and the tall window through which the map table is seen from the street. */
export function buildPilotFront(frame, style) {
    buildDoor(frame, style);
    buildRose(frame.facing("south", [0, ROSE_Y, 0]));
    setPilasters(frame, style);
    frame.fill([4, 2, 1], [8, 2, 1], "air");
    put(frame, [
        [3, 1, 1, "spruce_stairs[facing=west]"],
        [4, 1, 1, "spruce_slab[type=top]"],
        [5, 1, 1, "spruce_slab[type=top]"],
        [6, 1, 1, "spruce_slab[type=top]"],
        [7, 1, 1, "spruce_slab[type=top]"],
        [8, 1, 1, "spruce_slab[type=top]"],
        [9, 1, 1, "spruce_stairs[facing=east]"],
        [-6, 1, 1, "barrel[facing=up]"],
        [-6, 2, 1, "potted_cornflower"],
        [-3, 1, 1, "barrel[facing=up]"],
        [-3, 2, 1, "potted_azure_bluet"],
    ]);
}

function buildDoor(frame, { wood }) {
    frame.fill([-1, 0, 0], [1, 0, 0], "polished_andesite");
    for (const side of [-1, 1]) {
        frame.set(side, 1, 0, "stone_bricks");
        frame.set(side, 2, 0, "glass_pane");
        frame.set(side, 3, 0, `${wood}_planks`);
        frame.set(side * 2, HOOD - 1, 1, "lantern[hanging=true]");
    }
    frame.set(0, 1, 0, `${wood}_door[facing=north,half=lower]`);
    frame.set(0, 2, 0, `${wood}_door[facing=north,half=upper]`);
    frame.set(0, 3, 0, `${wood}_planks`);
    for (let x = -2; x <= 2; x++) {
        frame.set(x, HOOD, 1, `${COPPER}`);
        frame.set(x, HOOD, 2, `${COPPER}_stairs[facing=north]`);
    }
}

/** Four long needles on a dark disc with a light in the middle. */
function buildRose(frame) {
    for (let x = -2; x <= 2; x++) {
        for (let y = -2; y <= 2; y++) {
            if (Math.abs(x) + Math.abs(y) < 4) {
                frame.set(x, y, 0, Math.abs(x) + Math.abs(y) === 3 ? "prismarine_bricks" : "dark_prismarine");
            }
        }
    }
    frame.set(0, 0, 1, "waxed_copper_bulb[lit=true]");
    for (let step = 1; step <= 2; step++) {
        frame.set(step, 0, 1, `${NEEDLE}[facing=east]`);
        frame.set(-step, 0, 1, `${NEEDLE}[facing=west]`);
        frame.set(0, step, 1, `${NEEDLE}[facing=up]`);
        frame.set(0, -step, 1, `${NEEDLE}[facing=down]`);
    }
}

/** Posts in front of the wall carry small brackets, so that the ground floor throws a shadow. */
function setPilasters(frame, { wood, frame: post }) {
    for (const x of [-7, PILOT.half]) {
        frame.set(x, 1, 1, "stone_bricks");
        frame.set(x, 2, 1, `${post}[axis=y]`);
        frame.set(x, 3, 1, `${post}[axis=y]`);
        frame.set(x, upper, 1, `${wood}_stairs[facing=north]`);
    }
}
