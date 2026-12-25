import { put } from "../gasthaus-garkueche/pieces.js";
import { PILOT } from "./pilot-plan.js";

const { half, back, middle, upper, opening, stair, tower } = PILOT;
const FLOOR = upper + 1;
const RAIL = { x: opening.from - 1, z: opening.back - 1 };
const SPHERE = { x: -3, y: 11, z: -7 };
const BRASS = "waxed_cut_copper";

/** One large room under the hull: instruments in the middle, desks in the stern windows, the hall below. */
export function furnishStudy(frame, style) {
    setRails(frame, style);
    climbToLookout(frame, style);
    layRose(frame);
    hangSphere(frame);
    furnishDesks(frame, style);
    furnishCases(frame);
    furnishTable(frame, style);
    return [
        { name: "study, stair head", at: [1, FLOOR, stair.rows[1]] },
        { name: "study, under the sphere", at: [SPHERE.x, FLOOR, SPHERE.z] },
        { name: "study, stern windows", at: [-half, FLOOR, middle] },
        { name: "study, view of the map", at: [2, FLOOR, -4] },
        { name: "study, book wall", at: [5, FLOOR, -8] },
        { name: "study, instrument cases", at: [-7, FLOOR, -12] },
    ];
}

function setRails(frame, { wood, frame: post }) {
    const fence = `${wood}_fence`;
    frame.fill([RAIL.x, FLOOR, RAIL.z], [half - 1, FLOOR, RAIL.z], fence);
    frame.fill([RAIL.x, FLOOR, RAIL.z], [RAIL.x, FLOOR, -1], fence);
    frame.fill([RAIL.x + 1, upper, RAIL.z], [half - 1, upper, RAIL.z], `${post}[axis=x]`);
    const front = stair.rows[1] + 1;
    frame.fill([stair.from - 1, FLOOR, front], [0, FLOOR, front], fence);
    frame.fill([stair.from - 1, FLOOR, front], [stair.from - 1, FLOOR, stair.rows[0]], fence);
    for (const [x, z] of [[RAIL.x, RAIL.z], [RAIL.x, -1], [0, front], [stair.from - 1, front], [half - 1, RAIL.z]]) {
        frame.set(x, FLOOR, z, `${post}[axis=y]`);
        frame.set(x, FLOOR + 1, z, "lantern");
    }
}

/** Five steps along the front wall end at the door of the lookout. */
function climbToLookout(frame, { wood }) {
    const start = tower.x + 7;
    for (let step = 0; step < tower.deck - upper; step++) {
        const [x, y] = [start - step, FLOOR + step];
        frame.set(x, y, -1, `${wood}_stairs[facing=west]`);
        if (step > 0) {
            frame.set(x, y - 1, -1, `${wood}_stairs[facing=east,half=top]`);
            frame.set(x, y, -2, `${wood}_trapdoor[facing=north,half=bottom,open=true]`);
        }
        frame.fill([x, y + 1, -1], [x, y + 2, -1], "air");
    }
    put(frame, [
        [-6, FLOOR, -1, "barrel[facing=north]"],
        [-7, FLOOR, -1, "barrel[facing=north]"],
        [-7, FLOOR + 1, -1, "barrel[facing=north]"],
        [-7, FLOOR + 2, -1, "bookshelf"],
    ]);
}

/** A woven compass rose lies below the sphere. */
function layRose(frame) {
    for (let dx = -3; dx <= 3; dx++) {
        for (let dz = -2; dz <= 2; dz++) {
            const isNeedle = dx === 0 || dz === 0;
            const isRim = Math.abs(dx) === 3 || Math.abs(dz) === 2;
            const color = isNeedle ? "white" : isRim ? "cyan" : "light_blue";
            frame.set(SPHERE.x + dx, FLOOR, SPHERE.z + dz, `${color}_carpet`);
        }
    }
}

/** Two rings around a small sun, hung from the keel. */
function hangSphere(frame) {
    const { x, y, z } = SPHERE;
    for (let across = -2; across <= 2; across++) {
        for (let along = -2; along <= 2; along++) {
            if (Math.max(Math.abs(across), Math.abs(along)) === 2 && Math.abs(across) + Math.abs(along) < 4) {
                frame.set(x + across, y + along, z, "waxed_copper_bars");
                frame.set(x + across, y, z + along, `${BRASS}_slab[type=top]`);
            }
        }
    }
    const spokes = [[1, 0, 0, "east"], [-1, 0, 0, "west"], [0, 1, 0, "up"], [0, -1, 0, "down"], [0, 0, 1, "south"], [0, 0, -1, "north"]];
    spokes.forEach(([dx, dy, dz, facing]) => frame.set(x + dx, y + dy, z + dz, `waxed_lightning_rod[facing=${facing}]`));
    frame.set(x, y, z, "ochre_froglight");
    for (let top = y + 3; frame.isAir(x, top, z); top++) {
        frame.set(x, top, z, "iron_chain[axis=y]");
    }
}

/** Drawing desks stand in the light of the stern windows. A small telescope looks over the square. */
function furnishDesks(frame, { wood }) {
    const x = -half - 1;
    for (const z of [-10, -9, -5, -4]) {
        frame.set(x, FLOOR, z, `${wood}_stairs[facing=west,half=top]`);
    }
    put(frame, [
        [x, FLOOR + 1, -10, "lantern"],
        [x, FLOOR + 1, -9, "white_carpet"],
        [x, FLOOR + 1, -5, "white_carpet"],
        [x, FLOOR + 1, -4, "lantern"],
        [x + 2, FLOOR, -9, "spruce_stairs[facing=east]"],
        [x + 2, FLOOR, -5, "spruce_stairs[facing=east]"],
        [x, FLOOR, middle, `${wood}_fence`],
        [x, FLOOR + 1, middle, "waxed_lightning_rod[facing=west]"],
    ]);
}

/** Cases along the back wall: books below, instruments above. */
function furnishCases(frame) {
    const z = back + 1;
    for (let x = -half + 1; x <= stair.from - 2; x++) {
        const isPost = (x + half) % 2 === 0;
        frame.set(x, FLOOR, z, isPost ? "barrel[facing=south]" : "bookshelf");
    }
    put(frame, [
        [-9, FLOOR + 1, z, "bookshelf"],
        [-9, FLOOR + 2, z, "bookshelf"],
        [-8, FLOOR + 1, z, "waxed_copper_lantern"],
        [-7, FLOOR + 1, z, "waxed_weathered_copper_grate"],
        [-6, FLOOR + 1, z, "lantern"],
        [-5, FLOOR + 1, z, "bookshelf"],
        [-5, FLOOR + 2, z, "potted_fern"],
    ]);
}

/** Table for charts beside the view of the hall. */
function furnishTable(frame, { wood }) {
    frame.fill([0, FLOOR, -5], [1, FLOOR, -4], `${wood}_slab[type=top]`);
    put(frame, [
        [0, FLOOR + 1, -5, "white_carpet"],
        [1, FLOOR + 1, -5, "white_carpet"],
        [1, FLOOR + 1, -4, "candle[candles=4,lit=true]"],
        [0, FLOOR, -3, "spruce_stairs[facing=south]"],
        [1, FLOOR, -3, "spruce_stairs[facing=south]"],
    ]);
}
