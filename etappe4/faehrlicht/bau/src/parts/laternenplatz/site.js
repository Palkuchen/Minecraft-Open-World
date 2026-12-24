import { LAND_GATE, LEVELS } from "../../../../entwurf/src/plan.js";

export const GROUND = LEVELS[2].ground;
export const CENTER = { x: -130, z: 0 };
export const GATE_X = LAND_GATE.x;
export const GATE_BACK = GATE_X - 3;
export const GATE_PIER = 7;

/** The side of a stair that climbs along z towards the middle axis or away from it. */
export const inward = (side) => (side > 0 ? "north" : "south");
export const outward = (side) => (side > 0 ? "south" : "north");
