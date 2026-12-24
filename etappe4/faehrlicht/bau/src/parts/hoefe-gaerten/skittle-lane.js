const HALF = 1;
const BALL = "heavy_core";
const TRIANGLE = [[3, 0], [2, -1], [2, 1], [1, 0], [0, -1], [0, 1]];
const PINS = { rod: "end_rod[facing=up]", candle: "white_candle[candles=1,lit=true]", post: "birch_fence" };

/** One lane along x. The players throw from the east, the pins stand before a wall in the west. */
export function buildLane(canvas, [x, ground, z], { floor, inlay, pin, west, east }) {
    const from = x + west;
    const to = x + east;
    canvas.fill([from, ground, z - HALF], [to, ground, z + HALF], (px, _, pz) => laneFloor(px - from, to - px, pz - z, floor, inlay));
    for (const side of [-1, 1]) {
        const edge = z + side * (HALF + 1);
        canvas.fill([from, ground, edge], [to, ground, edge], "dark_oak_planks");
        canvas.fill([from, ground + 1, edge], [to, ground + 1, edge], "dark_oak_slab");
        canvas.set(to, ground + 1, edge, "stripped_oak_log[axis=y]");
        canvas.set(from, ground + 1, edge, "stripped_oak_log[axis=y]");
        canvas.set(from, ground + 2, edge, "stripped_oak_log[axis=y]");
    }
    buildBackstop(canvas, [from, ground, z]);
    TRIANGLE.forEach(([dx, dz]) => canvas.set(from + 2 + dx, ground + 1, z + dz, PINS[pin]));
    if (pin === "rod") {
        canvas.set(from + 3, ground + 1, z, "end_rod[facing=east]");
        canvas.set(from + 5, ground + 1, z, "air");
        canvas.set(from + 6, ground + 1, z + 1, "end_rod[facing=south]");
        canvas.set(from + 5, ground + 1, z - 1, BALL);
    }
    canvas.set(to, ground + 1, z + (pin === "post" ? -1 : 1), BALL);
}

/** Boards with arrow marks near the throwing line and a pale floor under the pins. */
function laneFloor(fromWest, fromEast, side, floor, inlay) {
    if (fromWest <= 6) {
        return "smooth_sandstone";
    }
    if (fromEast === 1 || (side === 0 && [3, 5].includes(fromEast))) {
        return inlay;
    }
    return floor;
}

/** A padded wall with a small roof that catches the balls. */
function buildBackstop(canvas, [x, ground, z]) {
    canvas.fill([x, ground + 1, z - HALF], [x, ground + 1, z + HALF], "hay_block[axis=z]");
    canvas.fill([x, ground + 2, z - HALF], [x, ground + 2, z + HALF], "spruce_planks");
    for (let dz = -HALF - 1; dz <= HALF + 1; dz++) {
        canvas.set(x, ground + 3, z + dz, "dark_oak_slab");
    }
    canvas.set(x - 1, ground + 1, z, "spruce_stairs[facing=east]");
}

/** A rack with the balls and a board on which candles count the points. */
export function buildScoreFrame(frame) {
    for (const x of [-2, 2]) {
        frame.fill([x, 1, 0], [x, 3, 0], "stripped_oak_log[axis=y]");
    }
    frame.fill([-1, 1, 0], [1, 1, 0], "spruce_slab[type=top]");
    frame.set(-1, 2, 0, BALL);
    frame.set(1, 2, 0, BALL);
    frame.fill([-1, 3, 0], [1, 3, 0], "stripped_dark_oak_log[axis=x]");
    for (let x = -2; x <= 2; x++) {
        frame.set(x, 4, 0, "dark_oak_slab");
    }
    frame.set(0, 2, 0, "lantern[hanging=true]");
}
