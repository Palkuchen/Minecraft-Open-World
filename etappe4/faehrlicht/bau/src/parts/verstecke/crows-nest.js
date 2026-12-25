import { Catwalk } from "./catwalk.js";

const MAST = { x: -76, z: -82, foot: 71, top: 107 };
const MAST_LOG = "stripped_spruce_log[axis=y]";
const RAIL = "spruce";
/** Eight cells around the mast, starting where the gangway arrives and turning against the sun. */
const RING = [[1, 1], [1, 0], [1, -1], [0, -1], [-1, -1], [-1, 0], [-1, 1], [0, 1]];
const START = 85;
const HALF_STEPS = 21;
const FLOOR = 95;
const RADIUS_SQUARED = 17;
const KEEL_RING = [7, 10];
const YARD_HEIGHT = 102;
const YARD_REACH = 4;
/** Upper ends of the rope nets, from the mast outwards. */
const NET_TOPS = [105, 103, 101, 99];
const SIDES = [[1, 0], [-1, 0], [0, 1], [0, -1]];

const inNest = (dx, dz) => dx * dx + dz * dz <= RADIUS_SQUARED;
const isRim = (dx, dz) => inNest(dx, dz) && SIDES.some(([ax, az]) => !inNest(dx + ax, dz + az));
/** Above the last five steps the floor stays open. */
const isHatch = (dx, dz) => RING.slice(0, 5).some(([x, z]) => x === dx && z === dz);

/** A ship's mast in the yard behind haus-3: steps around it and a round lookout with ropes, cushions and a spyglass. */
export function buildCrowsNest(canvas) {
    raiseMast(canvas);
    windSteps(canvas);
    layFloor(canvas);
    setRim(canvas);
    guardHatch(canvas);
    furnish(canvas);
    furlSail(canvas);
    stretchRopes(canvas);
    return { name: "crow's nest", at: [MAST.x - 2, FLOOR + 1, MAST.z + 1] };
}

function raiseMast(canvas) {
    const { x, z, foot, top } = MAST;
    canvas.fill([x, foot, z], [x, top, z], MAST_LOG);
    canvas.set(x, top + 1, z, "waxed_cut_copper_slab");
    canvas.set(x, top + 2, z, "waxed_lightning_rod[facing=up]");
    for (const [dx, dz] of SIDES) {
        canvas.set(x + dx, foot + 1, z + dz, dx === 0 ? "stone_bricks" : "mossy_stone_bricks");
        canvas.set(x + dx, foot + 2, z + dz, `stone_brick_stairs[facing=${dx > 0 ? "west" : dx < 0 ? "east" : dz > 0 ? "north" : "south"}]`);
    }
}

function windSteps(canvas) {
    const way = new Catwalk(canvas);
    way.lay(MAST.x, START, MAST.z + 1, "oak_slab");
    for (let index = 0; index < HALF_STEPS; index++) {
        const [dx, dz] = RING[index % RING.length];
        const isHalf = index % 2 === 0;
        const [x, y, z] = [MAST.x + dx, START + Math.floor(index / 2), MAST.z + dz];
        way.lay(x, y, z, isHalf ? "oak_slab" : "oak_planks", { half: isHalf, stair: true });
        if (isHalf) {
            canvas.setIfAir(x, y - 1, z, "oak_slab[type=top]");
        }
    }
    way.rail(RAIL, { open: (x, z, feet) => (z > MAST.z + 1 && feet < START + 1) || feet > FLOOR - 1 });
}

function layFloor(canvas) {
    each((dx, dz, x, z) => {
        const far = dx * dx + dz * dz;
        if (inNest(dx, dz) && !isHatch(dx, dz)) {
            canvas.setIfAir(x, FLOOR, z, far <= 2 ? "spruce_planks" : isRim(dx, dz) ? "dark_oak_planks" : "oak_planks");
        }
        if (far >= KEEL_RING[0] && far <= KEEL_RING[1]) {
            canvas.setIfAir(x, FLOOR - 1, z, `dark_oak_stairs[facing=${inward(dx, dz)},half=top]`);
        }
    });
}

function inward(dx, dz) {
    if (Math.abs(dx) >= Math.abs(dz)) {
        return dx > 0 ? "west" : "east";
    }
    return dz > 0 ? "north" : "south";
}

/** Staves like those of a barrel, with a rope above them between eight posts. */
function setRim(canvas) {
    each((dx, dz, x, z) => {
        if (!isRim(dx, dz)) {
            return;
        }
        canvas.set(x, FLOOR + 1, z, "stripped_spruce_log[axis=y]");
        const isPost = Math.abs(dx) === Math.abs(dz) || dx === 0 || dz === 0;
        const isSpyhole = dx === 2 && dz === 3;
        if (isSpyhole) {
            return;
        }
        if (isPost) {
            canvas.set(x, FLOOR + 2, z, `${RAIL}_fence`);
        } else {
            canvas.set(x, FLOOR + 2, z, `${RAIL}_trapdoor[facing=${inward(dx, dz)},half=bottom]`);
        }
    });
}

function guardHatch(canvas) {
    for (const [dx, dz] of [[2, -2], [2, -1], [2, 0], [2, 1], [1, 2], [0, 1], [0, -2], [1, -2]]) {
        canvas.set(MAST.x + dx, FLOOR + 1, MAST.z + dz, `${RAIL}_fence`);
    }
}

function furnish(canvas) {
    const { x, z } = MAST;
    const y = FLOOR + 1;
    canvas.set(x, y, z + 3, `${RAIL}_fence`);
    canvas.set(x, y + 1, z + 3, "grindstone[face=floor,facing=north]");
    canvas.set(x - 1, y + 1, z + 3, "waxed_lightning_rod[facing=west]");
    canvas.set(x + 1, y + 1, z + 3, "waxed_lightning_rod[facing=east]");
    canvas.set(x - 3, y, z, "light_blue_wool_slab");
    canvas.set(x - 3, y, z - 1, "white_wool_slab");
    canvas.set(x - 3, y, z + 1, "yellow_wool_slab");
    canvas.set(x - 2, y, z - 2, "barrel[facing=up]");
    canvas.set(x - 2, y + 1, z - 2, "potted_cornflower");
    canvas.set(x - 1, y, z - 3, "light_blue_wool_slab");
    canvas.set(x - 2, y, z + 2, "barrel[facing=up]");
    canvas.set(x - 2, y + 1, z + 2, "lantern");
    canvas.set(x + 2, y + 1, z - 2, "lantern");
}

/** The yard above the lookout carries a rolled sail and the big lantern. */
function furlSail(canvas) {
    const { x, z } = MAST;
    canvas.fill([x, YARD_HEIGHT, z - YARD_REACH], [x, YARD_HEIGHT, z - 1], "stripped_oak_log[axis=z]");
    canvas.fill([x, YARD_HEIGHT, z + 1], [x, YARD_HEIGHT, z + YARD_REACH], "stripped_oak_log[axis=z]");
    for (let across = 1; across < YARD_REACH; across++) {
        for (const side of [-1, 1]) {
            canvas.set(x, YARD_HEIGHT - 1, z + side * across, across === 2 ? "white_wool" : "white_wool_slab[type=top]");
        }
    }
    canvas.set(x, YARD_HEIGHT - 1, z + YARD_REACH, "iron_chain[axis=y]");
    canvas.set(x, YARD_HEIGHT - 2, z + YARD_REACH, "lantern[hanging=true]");
    canvas.set(x + 1, MAST.top, z, "orange_wool");
    canvas.set(x + 2, MAST.top, z, "orange_wool_slab[type=top]");
    canvas.set(x + 1, MAST.top - 1, z, "white_wool_slab[type=top]");
}

/** Rigging: nets from the rim to the mast head, ropes from the yard to the rim and a hoist with a crate down to the wall. */
function stretchRopes(canvas) {
    const { x, z } = MAST;
    for (const side of [-1, 1]) {
        NET_TOPS.forEach((top, index) => {
            canvas.fill([x + side * (index + 1), FLOOR + 3, z], [x + side * (index + 1), top, z], (_, y) => (y > FLOOR + 3 || index === NET_TOPS.length - 1 ? "iron_bars" : "air"));
        });
    }
    canvas.fill([x, FLOOR + 3, z - YARD_REACH], [x, YARD_HEIGHT - 1, z - YARD_REACH], "iron_chain[axis=y]");
    const hoist = x - 4;
    canvas.fill([hoist, FLOOR - 7, z - 1], [hoist, FLOOR - 1, z - 1], "iron_chain[axis=y]");
    canvas.set(hoist, FLOOR - 8, z - 1, "barrel[facing=up]");
}

function each(visit) {
    for (let dx = -4; dx <= 4; dx++) {
        for (let dz = -4; dz <= 4; dz++) {
            visit(dx, dz, MAST.x + dx, MAST.z + dz);
        }
    }
}
