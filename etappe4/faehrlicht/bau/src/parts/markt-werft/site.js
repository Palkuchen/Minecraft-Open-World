import { AREAS, LEVELS, SEA_LEVEL } from "../../../../entwurf/src/plan.js";

export const DECK = LEVELS[0].ground;
export const FEET = DECK + 1;
export const SEA = SEA_LEVEL;
export const MARKET = AREAS.find((area) => area.id === "marktdeck");
/** Middle of the boat on the slip. */
export const BOAT = { x: -44, z: -42 };
const SEABED = 50;

export const isOverWater = (x, z) => Math.hypot(x, z) < LEVELS[0].inner;

export const wet = (state) => (state.includes("[") ? state.replace("]", ",waterlogged=true]") : `${state}[waterlogged=true]`);

/** Reaches down to the seabed as far as the ground below belongs to this part. */
export function pile(canvas, x, z, top = DECK - 1) {
    for (let y = SEABED + 1; y <= top; y++) {
        if (canvas.allows(x, y, z)) {
            canvas.set(x, y, z, "spruce_log[axis=y]");
        }
    }
}

/** A pole whose arm holds a lantern away from the way. */
export function lanternPole(canvas, [x, base, z], [armX, armZ], height = 4) {
    canvas.fill([x, base + 1, z], [x, base + height, z], "dark_oak_fence");
    canvas.set(x + armX, base + height, z + armZ, "dark_oak_fence");
    canvas.set(x + armX, base + height - 1, z + armZ, "lantern[hanging=true]");
}
