import { EAVES, SHAFT, STONE } from "./smithy-plan.js";

const HEARTH = { west: 1, east: 5, back: -11, front: -9 };
const TOP = 16;
const CENTER = (SHAFT.west + SHAFT.east) / 2;
const HOOD = "waxed_cut_copper";
const MASONRY = "bricks";

/** The hearth at the back of the hall. Its rim is too high to step on, so nobody walks into the embers. */
export function buildForge(frame) {
    const { west, east, back, front } = HEARTH;
    frame.fill([west, 1, back], [east, 1, front], STONE);
    frame.fill([west, 2, front], [east, 2, front], "polished_tuff_slab");
    for (const x of [west, east]) {
        frame.fill([x, 2, back], [x, 2, front], "polished_tuff");
        frame.fill([x, 3, front], [x, EAVES - 1, front], "tuff_brick_wall");
    }
    frame.fill([west, 3, back], [west, EAVES - 1, back], STONE);
    frame.fill([east, 3, back], [east, EAVES - 1, back], STONE);
    layEmbers(frame);
    buildHood(frame);
    buildShaft(frame);
}

function layEmbers(frame) {
    frame.fill([SHAFT.west, 2, HEARTH.back], [SHAFT.east, 2, HEARTH.front - 1], "magma_block");
    frame.set(SHAFT.west, 2, HEARTH.back, "coal_block");
    frame.set(SHAFT.east, 2, HEARTH.front - 1, "coal_block");
    frame.set(CENTER, 3, HEARTH.front - 1, "campfire[lit=true,facing=south]");
    frame.fill([SHAFT.west, 3, SHAFT.back + 1], [SHAFT.east, EAVES, SHAFT.back + 1], MASONRY);
}

/** Copper plates gather the smoke and lead it to the shaft. */
function buildHood(frame) {
    const { west, east, back, front } = HEARTH;
    for (let x = west; x <= east; x++) {
        frame.set(x, EAVES, front, `${HOOD}_stairs[facing=north]`);
    }
    for (let z = back; z < front; z++) {
        frame.set(west, EAVES, z, `${HOOD}_stairs[facing=east]`);
        frame.set(east, EAVES, z, `${HOOD}_stairs[facing=west]`);
    }
    for (let x = SHAFT.west; x <= SHAFT.east; x++) {
        frame.set(x, EAVES + 1, front - 1, `${HOOD}_stairs[facing=north]`);
    }
}

/** The stack stands outside the back wall on a broad foot and rises far above the ridge. */
function buildShaft(frame) {
    const { west, east, back, front } = SHAFT;
    frame.fill([west - 1, 1, back], [east + 1, EAVES - 2, back], STONE);
    frame.set(west - 1, EAVES - 1, back, "tuff_brick_stairs[facing=east]");
    frame.set(east + 1, EAVES - 1, back, "tuff_brick_stairs[facing=west]");
    frame.fill([west, EAVES - 1, back], [east, EAVES - 1, back], STONE);
    frame.fill([west, EAVES, back], [east, TOP, back + 1], MASONRY);
    frame.fill([west, EAVES + 1, front], [east, TOP, front], MASONRY);
    crown(frame);
}

function crown(frame) {
    const { west, east, back, front } = SHAFT;
    const middle = (back + front) / 2;
    const ring = (y, draw) => {
        for (let x = west; x <= east; x++) {
            for (let z = back; z <= front; z++) {
                if (x === west || x === east || z !== middle) {
                    frame.set(x, y, z, draw(x, z));
                }
            }
        }
    };
    ring(TOP - 3, () => STONE);
    ring(TOP, () => STONE);
    ring(TOP + 1, (x, z) => (x !== CENTER && z !== middle ? "tuff_brick_wall" : "air"));
    ring(TOP + 2, () => "tuff_brick_slab");
    frame.set(CENTER, TOP, middle, "campfire[lit=true]");
}
