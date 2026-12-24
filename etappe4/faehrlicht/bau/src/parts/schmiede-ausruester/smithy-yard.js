import { BACK, HALF, STONE, YARD_DOOR } from "./smithy-plan.js";

const SHED = { west: -8, east: 0, front: BACK - 3 };
const END = HALF + 2;
const LOG = "stripped_oak_log";

/** A small yard between the house and the town wall, with a shed for wood and coal. */
export function buildYard(frame) {
    buildShed(frame);
    fillShed(frame);
    enclose(frame);
    frame.set(HALF, 1, BACK - 1, "barrel[facing=up]");
    frame.set(HALF, 2, BACK - 1, "lantern");
    furnishSunnySide(frame);
    buildHitchingRail(frame);
}

/** A bench against the rail and tools on the foot of the chimney. */
function furnishSunnySide(frame) {
    for (let x = 2; x <= 4; x++) {
        frame.set(x, 1, SHED.front, "spruce_stairs[facing=north]");
    }
    frame.set(2, 2, BACK - 2, "tripwire_hook[facing=north]");
    frame.set(3, 2, BACK - 2, "grindstone[face=wall,facing=north]");
    frame.set(4, 2, BACK - 2, "tripwire_hook[facing=north]");
    frame.set(END - 1, 1, SHED.front, "barrel[facing=up]");
    frame.set(END - 1, 2, SHED.front, "potted_fern");
}

/** Where horses wait on the side towards the square. */
function buildHitchingRail(frame) {
    const [x, first, last] = [HALF + 3, -9, -3];
    frame.fill([x, 2, first], [x, 2, last], "dark_oak_fence");
    for (const z of [first, (first + last) / 2, last]) {
        frame.set(x, 1, z, "dark_oak_fence");
    }
    frame.set(x, 1, first + 1, "water_cauldron[level=3]");
    frame.set(x, 1, last - 1, "hay_block[axis=x]");
}

function buildShed(frame) {
    const { west, east, front } = SHED;
    for (let x = west; x <= east; x++) {
        frame.set(x, 4, front + 1, "deepslate_tile_slab[type=top]");
        frame.set(x, 4, front, "deepslate_tile_slab");
    }
    for (const x of [west, (west + east) / 2, east]) {
        frame.fill([x, 1, front], [x, 3, front], "dark_oak_fence");
    }
}

function fillShed(frame) {
    const back = BACK - 1;
    frame.fill([-7, 1, back], [-5, 2, back], `${LOG}[axis=z]`);
    frame.set(-6, 3, back, `${LOG}[axis=z]`);
    frame.fill([-3, 1, back], [-2, 1, back], "coal_block");
    frame.set(-1, 1, back, "raw_iron_block");
    frame.set(0, 1, back, "barrel[facing=up]");
    frame.set(0, 2, back, "lantern");
    frame.set(-4, 1, back, "barrel[facing=up]");
    frame.set(-4, 2, back, "lantern");
}

/** Low walls at both ends and a rail with a gate towards the town wall. */
function enclose(frame) {
    for (const x of [-END, END]) {
        frame.fill([x, 1, SHED.front], [x, 1, BACK - 1], "tuff_brick_wall");
        frame.fill([x, 1, SHED.front], [x, 2, SHED.front], STONE);
        frame.set(x, 3, SHED.front, "lantern");
    }
    for (let x = SHED.east + 1; x < END; x++) {
        frame.set(x, 1, SHED.front, x === YARD_DOOR ? "dark_oak_fence_gate[facing=north]" : "dark_oak_fence");
    }
}
