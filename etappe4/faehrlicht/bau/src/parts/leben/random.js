import { chance } from "../../../../entwurf/src/noise.js";

const STRIDE = 31;

/** A row of numbers between 0 and 1 that is the same in every run. */
export function dice(x, z, seed) {
    let roll = 0;
    const next = () => chance(x * STRIDE + roll++, z, seed);
    return {
        next,
        between: (from, to) => from + (to - from) * next(),
        pick: (list) => list[Math.floor(next() * list.length)],
    };
}

export const pickAt = (list, x, z, seed) => list[Math.floor(chance(x, z, seed) * list.length)];
