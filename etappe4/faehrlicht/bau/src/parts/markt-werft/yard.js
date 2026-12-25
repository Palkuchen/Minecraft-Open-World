import { DECK, lanternPole } from "./site.js";

const KETTLE = [-39, -49];
const LOGS = [
    { z: -34, up: 1, from: -59, to: -53 },
    { z: -33, up: 1, from: -60, to: -53 },
    { z: -33, up: 2, from: -59, to: -54 },
];

/** Timber, sawhorse and tar kettle keep clear of the boat builder's place and of the quay road. */
export function furnishYard(canvas) {
    stackTimber(canvas);
    buildSawhorse(canvas);
    buildKettle(canvas);
    lanternPole(canvas, [-60, DECK, -35], [0, -1]);
    lanternPole(canvas, [-53, DECK, -47], [0, 1]);
    return [{ name: "Platz des Bootsbauers", at: [-57, DECK + 1, -41] }];
}

function stackTimber(canvas) {
    for (const { z, up, from, to } of LOGS) {
        canvas.fill([from, DECK + up, z], [to, DECK + up, z], "spruce_log[axis=x]");
    }
    canvas.set(-59, DECK + 2, -34, "spruce_slab");
    for (const [z, wood] of [[-50, "acacia"], [-49, "acacia"]]) {
        canvas.fill([-36, DECK + 1, z], [-34, DECK + 1, z], "spruce_slab");
        canvas.fill([-36, DECK + 2, z], [-34, DECK + 2, z], `${wood}_slab[type=double]`);
    }
    canvas.fill([-36, DECK + 1, -50], [-34, DECK + 1, -49], "acacia_slab[type=double]");
    canvas.fill([-35, DECK + 2, -50], [-34, DECK + 2, -49], "acacia_slab");
    canvas.set(-36, DECK + 2, -50, "acacia_slab");
    canvas.set(-36, DECK + 2, -49, "air");
}

/** A trunk on two trestles, half of it already squared. */
function buildSawhorse(canvas) {
    const z = -37;
    for (const x of [-57, -55]) {
        canvas.set(x, DECK + 1, z, "spruce_fence");
        canvas.set(x, DECK + 1, z - 1, "spruce_stairs[facing=south]");
        canvas.set(x, DECK + 1, z + 1, "spruce_stairs[facing=north]");
    }
    canvas.fill([-58, DECK + 2, z], [-57, DECK + 2, z], "spruce_log[axis=x]");
    canvas.fill([-56, DECK + 2, z], [-54, DECK + 2, z], "stripped_spruce_log[axis=x]");
}

/** Mud looks like tar, open flaps are the rim of the copper kettle. */
function buildKettle(canvas) {
    const [x, z] = KETTLE;
    canvas.set(x, DECK + 1, z, "campfire[lit=true,facing=south]");
    canvas.set(x, DECK, z, "cobblestone");
    canvas.set(x, DECK + 2, z, "mud");
    for (const [dx, dz, facing] of [[1, 0, "east"], [-1, 0, "west"], [0, 1, "south"], [0, -1, "north"]]) {
        canvas.set(x + dx, DECK + 2, z + dz, `waxed_exposed_copper_trapdoor[facing=${facing},open=true]`);
    }
    for (const [dx, dz] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) {
        canvas.set(x + dx, DECK + 1, z + dz, "cobblestone_wall");
        canvas.set(x + dx, DECK + 2, z + dz, "stone_brick_slab");
    }
    canvas.set(x - 2, DECK + 1, z - 1, "barrel[facing=up]");
    canvas.set(x - 2, DECK + 1, z, "composter[level=0]");
}
