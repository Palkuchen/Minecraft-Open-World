import { BOAT, DECK } from "./site.js";

const SOUTH = { west: -48, east: -38, inner: BOAT.z + 5, outer: BOAT.z + 7, up: 4 };
const NORTH = { west: -46, east: -41, z: BOAT.z - 5, up: 2 };
const POST_EVERY = 5;

/** A walk along the open side with its own steps, and a low trestle on the other side. */
export function buildScaffolds(canvas) {
    const { west, east, inner, outer, up } = SOUTH;
    const floor = DECK + up;
    canvas.fill([west, floor, inner], [east, floor, outer], "spruce_slab[type=top]");
    for (let x = west; x <= east; x += POST_EVERY) {
        canvas.fill([x, DECK + 1, outer], [x, floor + 2, outer], "spruce_fence");
        canvas.fill([x, DECK + 1, inner], [x, floor - 1, inner], "spruce_fence");
        canvas.set(x, floor - 1, outer - 1, "spruce_fence");
        canvas.set(x, floor, outer - 1, "stripped_spruce_log[axis=z]");
        canvas.set(x, floor, inner, "stripped_spruce_log[axis=z]");
    }
    for (let x = west + 1; x < east; x++) {
        if ((x - west) % POST_EVERY !== 0) {
            canvas.set(x, floor + 1, outer, "spruce_fence");
        }
    }
    canvas.set(east, floor + 1, inner + 1, "spruce_fence");
    canvas.set(east, floor + 1, inner, "spruce_fence");
    buildSteps(canvas);
    canvas.set(west + POST_EVERY, floor + 3, outer, "lantern");
    canvas.set(east, floor + 3, outer, "lantern");
    canvas.set(east - 1, floor + 1, outer - 1, "barrel[facing=up]");
    buildTrestle(canvas);
    return [{ name: "Gerüst am Boot", at: [west + 4, floor + 1, outer - 1] }];
}

function buildSteps(canvas) {
    const { west, inner, outer, up } = SOUTH;
    for (let step = 1; step <= up; step++) {
        const x = west - up - 1 + step;
        for (let z = inner; z < outer; z++) {
            canvas.set(x, DECK + step, z, "spruce_stairs[facing=east]");
            if (step > 1) {
                canvas.set(x, DECK + step - 1, z, "spruce_stairs[facing=west,half=top]");
            }
        }
    }
    canvas.fill([west - 1, DECK + 1, outer - 1], [west - 1, DECK + 2, outer - 1], "spruce_fence");
}

function buildTrestle(canvas) {
    const { west, east, z, up } = NORTH;
    canvas.fill([west, DECK + up, z], [east, DECK + up, z], "spruce_slab[type=top]");
    for (const x of [west + 1, east - 1]) {
        canvas.set(x, DECK + 1, z, "spruce_fence");
        canvas.set(x, DECK + up, z, "stripped_spruce_log[axis=z]");
    }
    canvas.set(west, DECK + up + 1, z, "stripped_oak_wood");
}
