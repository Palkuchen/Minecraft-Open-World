import { SEA, wet } from "./timber.js";

const AROUND = [-1, 0, 1].flatMap((dx) => [-1, 0, 1].map((dz) => [dx, dz]));

/**
 * Horizontal cuts through a ship whose bow points west. Every course has its own width and its own ends,
 * so the sides curve in towards the keel and the bow leans forward.
 */
export function shipLines({ middle, bow, stern, courses }) {
    const holds = (x, y, z) => {
        const course = courses[y];
        if (!course || x < bow + course.rake || x > stern - (course.tuck ?? 0)) {
            return false;
        }
        const part = x < middle ? (middle - x) / (middle - bow - course.rake + 1.4) : (x - middle) / (stern - (course.tuck ?? 0) - middle + 1.4);
        return Math.abs(z) <= Math.floor(course.half * (1 - part ** (x < middle ? 2.3 : 8)) ** 0.6 + 0.4);
    };
    const isEdge = (x, y, z) => holds(x, y, z) && AROUND.some(([dx, dz]) => !holds(x + dx, y, z + dz));
    return { holds, isEdge, bow, stern };
}

/** Planks up to `deck`, solid inside. Where the ship flares, the lower edge of a plank is a turned stair. */
export function layPlanks(canvas, lines, { bottom, deck, wood }) {
    for (let y = bottom; y <= deck; y++) {
        for (let x = lines.bow; x <= lines.stern; x++) {
            for (let z = -6; z <= 6; z++) {
                if (lines.holds(x, y, z)) {
                    const flared = !lines.holds(x, y - 1, z) && y < deck ? flare(lines, x, y, z) : null;
                    const state = flared ? `${wood(y)}_stairs[facing=${flared},half=top]` : `${wood(y)}_planks`;
                    canvas.set(x, y, z, flared && y <= SEA ? wet(state) : state);
                }
            }
        }
    }
}

/** The way back to the ship for a free edge, or nothing inside of it. */
function flare(lines, x, y, z) {
    if (z !== 0 && !lines.holds(x, y, z + Math.sign(z))) {
        return z > 0 ? "north" : "south";
    }
    if (!lines.holds(x - 1, y, z)) {
        return "east";
    }
    return lines.holds(x + 1, y, z) ? null : "west";
}
