import { HILL, LIGHTHOUSE } from "../../../../entwurf/src/plan.js";

export const PANE_ROWS = 5;
/** Height of the lowest row above the ground of the hill. */
export const PANE_BASE = LIGHTHOUSE.height + 3;
export const PANE_OPEN = "shroomlight";
export const PANE_CLOSED = "gray_stained_glass";
export const LANDS_OPEN = 1;

const REACH = 4;
const HALF_SIDE = 2;

/** One row, clockwise as seen from above. It starts in the middle of the east side, which looks at the town. */
function lap() {
    const side = Array.from({ length: 2 * HALF_SIDE + 1 }, (_, index) => index - HALF_SIDE);
    const ring = [
        ...side.map((along) => [REACH, along]),
        ...side.map((along) => [-along, REACH]),
        ...side.map((along) => [-REACH, -along]),
        ...side.map((along) => [along, -REACH]),
    ];
    return [...ring.slice(HALF_SIDE), ...ring.slice(0, HALF_SIDE)];
}

/** World positions of the 100 fields, land 1 first. The light climbs row by row from the bottom to the top. */
export const PANES = Array.from({ length: PANE_ROWS }, (_, row) => lap().map(([x, z]) => [LIGHTHOUSE.x + x, HILL.ground + PANE_BASE + row, LIGHTHOUSE.z + z])).flat();
