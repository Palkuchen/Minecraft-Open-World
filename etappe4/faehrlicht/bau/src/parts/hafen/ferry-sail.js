import { DECK } from "./timber.js";

const MAST = 11;
const TOP = 88;
const YARDS = { low: 73, high: 85, reach: 6 };
const BELLY = 3;
const STRIPES = new Set([2, 5]);
const NEST = 86;

/** One square sail in front of the mast. It hangs behind the place of arrival, so the view west stays free. */
export function raiseMast(canvas) {
    canvas.fill([MAST, DECK + 1, 0], [MAST, TOP, 0], "stripped_spruce_log[axis=y]");
    canvas.set(MAST, TOP + 1, 0, "dark_oak_fence");
    canvas.fill([MAST - 1, TOP, 0], [MAST - 3, TOP, 0], "orange_wool");
    canvas.set(MAST - 1, TOP - 1, 0, "orange_wool");
    for (const y of [YARDS.low, YARDS.high]) {
        canvas.fill([MAST - 1, y, -YARDS.reach], [MAST - 1, y, YARDS.reach], "stripped_dark_oak_log[axis=z]");
    }
    spreadSail(canvas);
    for (const side of [-1, 1]) {
        canvas.fill([MAST - 1, DECK + 3, side * 5], [MAST - 1, YARDS.low - 1, side * 5], "iron_chain[axis=y]");
    }
    for (let dx = -1; dx <= 1; dx++) {
        for (let dz = -1; dz <= 1; dz++) {
            const isHatch = dx === 1 && dz === 0;
            if ((dx || dz) && !isHatch) {
                canvas.set(MAST + dx, NEST, dz, "spruce_slab[type=top]");
            }
        }
    }
    canvas.fill([MAST + 1, DECK + 3, 0], [MAST + 1, NEST, 0], "ladder[facing=east]");
    canvas.set(MAST, NEST + 1, 1, "dark_oak_trapdoor[facing=north,open=true]");
    canvas.set(MAST, NEST + 1, -1, "dark_oak_trapdoor[facing=south,open=true]");
}

/** A pillow of rounded steps: full in the middle, flat at the yards and at both sides. */
function belly(y, z) {
    const up = (y - (YARDS.low + YARDS.high) / 2 + 0.5) / 5.6;
    const across = z / (YARDS.reach + 0.4);
    return Math.round(BELLY * Math.max(0, 1 - Math.abs(up) ** 2.4 - Math.abs(across) ** 2.4) ** 0.6);
}

/** Neighbouring rows overlap, so that the cloth has no holes where it bends. */
function spreadSail(canvas) {
    for (let y = YARDS.low + 1; y < YARDS.high; y++) {
        for (let z = -YARDS.reach; z <= YARDS.reach; z++) {
            const [here, above] = [belly(y, z), y + 1 < YARDS.high ? belly(y + 1, z) : 0];
            const [from, to] = [Math.min(here, above), Math.max(here, above)];
            canvas.fill([MAST - 1 - to, y, z], [MAST - 1 - from, y, z], STRIPES.has(Math.abs(z)) ? "orange_wool" : "white_wool");
        }
    }
}
