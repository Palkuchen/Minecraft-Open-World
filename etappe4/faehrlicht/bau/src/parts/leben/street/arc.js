import { LEVELS, polar, toPolar } from "../../../../../entwurf/src/plan.js";
import { isStreet } from "../../../../../entwurf/src/relief.js";

const DEGREES = 180 / Math.PI;

/** A point beside a street: `along` in blocks from the axis to the north, `aside` from its middle to the outside. */
export function besideStreet(index, along, aside) {
    const { street } = LEVELS[index];
    const { x, z } = polar(street + aside, (along / street) * DEGREES);
    return [Math.round(x), Math.round(z)];
}

export const lengthOf = (index) => (LEVELS[index].reach * LEVELS[index].street) / DEGREES;

/** Only the outermost row of paving may carry something. */
export function isWalkway(x, z) {
    return isStreet(x, z) && [[1, 0], [-1, 0], [0, 1], [0, -1]].every(([dx, dz]) => isStreet(x + dx, z + dz));
}

/** The compass direction that leads from here to the middle of the street. */
export function towardsStreet(index, x, z) {
    const { radius } = toPolar(x, z);
    const sign = radius > LEVELS[index].street ? -1 : 1;
    const [dx, dz] = [x * sign, z * sign];
    return Math.abs(dx) > Math.abs(dz) ? (dx > 0 ? "east" : "west") : dz > 0 ? "south" : "north";
}

export const OPPOSITE = { north: "south", south: "north", east: "west", west: "east" };
