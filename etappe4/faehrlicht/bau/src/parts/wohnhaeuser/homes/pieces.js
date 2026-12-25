import { bed, hearth } from "../../../kit/furniture.js";
import { FLOOR_HEIGHT, pick } from "../../../kit/walls.js";

export const UPPER = FLOOR_HEIGHT;
const FLUE = 7;

/** Places single blocks: `[x, y, z, state]`, with `y` counted from the floor one stands on. */
export function put(frame, floor, cells) {
    cells.forEach(([x, y, z, state]) => frame.set(x, floor + y, z, state));
}

export function layRug(frame, floor, [x0, z0], [x1, z1], color, rim = color) {
    for (let x = x0; x <= x1; x++) {
        for (let z = z0; z <= z1; z++) {
            const isRim = x === x0 || x === x1 || z === z0 || z === z1;
            frame.setIfAir(x, floor + 1, z, `${isRim ? rim : color}_carpet`);
        }
    }
}

/** The fire stands in the middle of a side wall. Its flue goes up through the roof or into a chimney outside. */
export function lightHearth(h, side = "left") {
    const { frame, half, middle, floors, style, plan } = h;
    const place = side === "left" ? frame.facing("east", [1 - half, 0, middle]) : frame.facing("west", [half - 1, 0, middle]);
    if (!plan.features.some(([name]) => name === "outerChimney")) {
        hearth(place, floors * FLOOR_HEIGHT + FLUE);
    } else {
        hearth(place, FLOOR_HEIGHT - 1);
        place.set(0, FLOOR_HEIGHT, 0, "bricks");
    }
    if (floors > 1) {
        place.set(-1, FLOOR_HEIGHT, 0, `${style.wood}_planks`);
        place.set(1, FLOOR_HEIGHT, 0, `${style.wood}_planks`);
    }
}

/** Beams across the room under the eaves, with lanterns at the given places. */
export function hangLamps({ frame, back, eaves, style }, xs, zs = [-2, -6]) {
    for (const x of xs) {
        frame.fill([x, eaves - 1, back + 1], [x, eaves - 1, -1], `${style.frame}[axis=z]`);
        zs.forEach((z) => frame.set(x, eaves - 2, z, "lantern[hanging=true]"));
    }
}

/** Lanterns right below the boards of the upper floor. */
export function hangFloorLamps({ frame }, places) {
    places.forEach(([x, z]) => frame.set(x, UPPER - 1, z, "lantern[hanging=true]"));
}

/** Climbs along the back wall to the left, with barrels below and a rail above. Returns the free foot. */
export function buildStair(h) {
    const { frame, half, back, style, seed } = h;
    const { wood } = style;
    const z = back + 1;
    const foot = half - UPPER;
    for (let step = 0; step < UPPER; step++) {
        const x = foot - step;
        for (const y of [2, 3]) {
            if (frame.get(x, y, back).name === "glass_pane") {
                frame.set(x, y, back, pick(style.wall, x, y, seed));
            }
        }
        frame.set(x, UPPER, z, "air");
        frame.set(x, step + 1, z, `${wood}_stairs[facing=west]`);
        if (step > 1) {
            frame.set(x, step, z, `${wood}_stairs[facing=east,half=top]`);
        }
        if (step < UPPER - 1) {
            frame.set(x, UPPER + 1, z + 1, `${wood}_fence`);
        }
    }
    frame.set(foot - 3, 1, z, "barrel[facing=south]");
    frame.set(foot - 3, 2, z, "barrel[facing=south]");
    frame.set(foot + 1, UPPER + 1, z, `${wood}_fence`);
}

/** Head against the wall in the given direction of the frame. */
export function setBed(frame, floor, [x, z], facing, wood, color) {
    bed(frame.facing(facing, [x, floor, z]), wood, color);
}

/** A sailing boat in small, three blocks long. */
export function setModelBoat(frame, [x, y, z], { hull, deck, sail }) {
    frame.set(x - 1, y, z, `${hull}_stairs[facing=east,half=top]`);
    frame.set(x, y, z, `${deck}_slab[type=double]`);
    frame.set(x + 1, y, z, `${hull}_stairs[facing=west,half=top]`);
    frame.set(x, y + 1, z, `${deck}_fence`);
    frame.set(x, y + 2, z, `${deck}_fence`);
    frame.set(x - 1, y + 1, z, `${sail}_wool_stairs[facing=east]`);
}
