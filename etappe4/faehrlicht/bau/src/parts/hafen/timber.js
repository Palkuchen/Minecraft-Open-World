import { LEVELS, SEA_LEVEL } from "../../../../entwurf/src/plan.js";

export const DECK = LEVELS[0].ground;
export const SEA = SEA_LEVEL;
export const SEABED = 50;

/** Pieces that leave room for water have to be filled with it below the surface. */
export function wet(state) {
    return state.includes("[") ? state.replace("]", ",waterlogged=true]") : `${state}[waterlogged=true]`;
}

/** A trunk that stands on the seabed. */
export function pile(canvas, x, z, top = DECK, wood = "spruce_log") {
    canvas.fill([x, SEABED + 1, z], [x, top, z], `${wood}[axis=y]`);
}

/** A slim pole on `base` whose arm holds a lantern away from the way. */
export function lanternPole(canvas, [x, base, z], [armX, armZ], height = 4) {
    canvas.fill([x, base + 1, z], [x, base + height, z], "dark_oak_fence");
    canvas.set(x + armX, base + height, z + armZ, "dark_oak_fence");
    canvas.set(x + armX, base + height - 1, z + armZ, "lantern[hanging=true]");
}

/** A straight rope between two points of the same row, ends included. */
export function rope(canvas, [x0, y, z0], [x1, , z1]) {
    canvas.fill([x0, y, z0], [x1, y, z1], `iron_chain[axis=${z0 === z1 ? "x" : "z"}]`);
}

/** Some hash of a place that repeats on every build. */
export { chance } from "../../../../entwurf/src/noise.js";
