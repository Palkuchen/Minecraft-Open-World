import { bench, put, smallTable, terraceTable } from "./pieces.js";

const DOOR = 4;
const HATCHES = [[-5, -3], [-1, 1]];
const SCALES = "dark_prismarine";

/** Two hatches with a counter to the street, the door beside them and a wooden fish on the eaves. */
export function buildCookshopFront(frame, { wood, frame: post }) {
    for (const [from, to] of HATCHES) {
        frame.fill([from, 2, 0], [to, 3, 0], "air");
        for (let x = from; x <= to; x++) {
            frame.set(x, 1, 0, x === (from + to) / 2 ? "barrel[facing=south]" : `${post}[axis=y]`);
            frame.set(x, 2, 0, "spruce_slab");
            frame.set(x, 4, 1, `${x % 2 ? "white" : "yellow"}_wool_stairs[facing=north]`);
        }
    }
    frame.set(-5, 1, 1, "barrel[facing=south]");
    frame.set(-5, 2, 1, "potted_fern");
    put(frame, [
        [DOOR, 0, 0, "polished_andesite"],
        [DOOR, 1, 0, `${wood}_door[facing=north,half=lower]`],
        [DOOR, 2, 0, `${wood}_door[facing=north,half=upper]`],
        [DOOR - 1, 2, 0, "glass_pane"],
        [DOOR + 1, 2, 0, "glass_pane"],
        [DOOR - 1, 4, 1, `${wood}_stairs[facing=north]`],
        [DOOR, 4, 1, `${wood}_planks`],
        [DOOR + 1, 4, 1, `${wood}_stairs[facing=north]`],
        [DOOR, 3, 1, "lantern[hanging=true]"],
    ]);
    raiseFish(frame);
    setSeats(frame, wood);
}

/** Seven long, swims above the hatches towards the pier. */
function raiseFish(frame) {
    const z = 2;
    const y = 7;
    frame.set(-3, y - 1, z, "spruce_fence");
    frame.set(1, y - 1, z, "spruce_fence");
    frame.set(-3, y - 2, z, "spruce_planks");
    frame.set(1, y - 2, z, "spruce_planks");
    put(frame, [
        [-4, y, z, `${SCALES}_stairs[facing=east,half=top]`],
        [-4, y + 1, z, `${SCALES}_stairs[facing=east]`],
        [-3, y, z, SCALES],
        [-3, y + 1, z, "ochre_froglight"],
        [-3, y + 2, z, `${SCALES}_stairs[facing=east]`],
        [-2, y, z, SCALES],
        [-2, y + 1, z, "prismarine_bricks"],
        [-2, y + 2, z, SCALES],
        [-1, y, z, SCALES],
        [-1, y + 1, z, "prismarine_bricks"],
        [-1, y + 2, z, `${SCALES}_stairs[facing=west]`],
        [0, y, z, `${SCALES}_stairs[facing=west,half=top]`],
        [0, y + 1, z, "prismarine_bricks"],
        [1, y, z, SCALES],
        [1, y + 1, z, SCALES],
        [2, y, z, `${SCALES}_stairs[facing=east,half=top]`],
        [2, y + 1, z, SCALES],
        [2, y + 2, z, `${SCALES}_stairs[facing=east]`],
    ]);
}

/** Stools at the hatches, tables at both ends of the house, all with a view of the water. */
function setSeats(frame, wood) {
    for (const x of [-3, -1, 1]) {
        frame.set(x, 1, 2, `${wood}_trapdoor[facing=south,half=top]`);
    }
    for (const side of [-1, 1]) {
        for (let x = 7; x <= 9; x++) {
            for (let z = -4; z <= 3; z++) {
                frame.setIfAir(side * x, 1, z, "spruce_trapdoor[facing=south,half=bottom]");
            }
        }
        bench(frame, [Math.min(side * 7, side * 9), 1, 0], [Math.max(side * 7, side * 9), 0], "spruce", "north");
        terraceTable(frame, [Math.min(side * 7, side * 9), 1, 1], Math.max(side * 7, side * 9), "dark_oak");
        frame.set(side * 8, 2, 1, "candle[candles=3,lit=true]");
        frame.fill([side * 9, 1, 3], [side * 9, 3, 3], `${wood}_fence`);
        frame.set(side * 9, 4, 3, "lantern");
        frame.set(side * 7, 1, -2, "barrel[facing=up]");
        frame.set(side * 7, 2, -2, "potted_flowering_azalea_bush");
    }
    smallTable(frame, [8, 1, -3], "dark_oak");
    frame.set(9, 1, -3, `${wood}_stairs[facing=east]`);
}
