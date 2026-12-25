import { fullBlock } from "../../kit/styles.js";
import { pick } from "../../kit/walls.js";

/** Lets a wall grow until it meets the planks of the roof. Corners outside the hull stay low. */
export function growToRoof(frame, cells, from, limit, stateAt) {
    for (const [x, z] of cells) {
        let top = from;
        while (top < limit && frame.isAir(x, top, z)) {
            top++;
        }
        for (let y = from; y < top && top < limit; y++) {
            frame.set(x, y, z, stateAt(x, y, z));
        }
    }
}

/** Curved ribs under the planks at chosen places along the hull. */
export function setRibs(frame, places, { middle, halfWidth, from, limit, wood }) {
    for (const x of places) {
        for (let z = middle - halfWidth + 1; z < middle + halfWidth; z++) {
            for (let y = from; y < limit; y++) {
                if (!frame.isAir(x, y + 1, z)) {
                    if (frame.isAir(x, y, z)) {
                        frame.set(x, y, z, `${wood}[axis=z]`);
                    }
                    break;
                }
            }
        }
    }
}

/**
 * A gable that grows out of the long side of a hull. The face stands at `face` and looks south, the ridge runs
 * inwards until it meets the hull. `half` is the distance from the middle to the outermost stair.
 */
export function buildCrossGable(frame, { x: middle, y: eaves, face, half, reach, style, seed, open = false }) {
    for (let across = -half; across <= half; across++) {
        const y = eaves + half - Math.abs(across);
        const rises = across < 0 ? "east" : "west";
        for (let z = face + 1; z >= face - reach && (z >= face || frame.isAir(middle + across, y, z)); z--) {
            const wood = z === face + 1 ? style.keel : style.roof;
            const isEdge = z === face + 1;
            if (across === 0) {
                frame.set(middle, y, z, isEdge ? `${wood}[axis=z]` : fullBlock(style.roof));
                frame.set(middle, y + 1, z, `${style.wood}_slab`);
            } else {
                frame.set(middle + across, y, z, `${isEdge ? style.wood : style.roof}_stairs[facing=${rises}]`);
                if (Math.abs(across) < half) {
                    frame.set(middle + across, y - 1, z, isEdge ? `${style.wood}_stairs[facing=${across < 0 ? "west" : "east"},half=top]` : fullBlock(style.wood));
                }
            }
        }
        for (let wallY = eaves; wallY < y - (across === 0 ? 0 : 1); wallY++) {
            frame.set(middle + across, wallY, face, pick(style.wall, across, wallY, seed));
            if (open) {
                hollow(frame, middle + across, wallY, face - 1, face - reach);
            }
        }
    }
}

/** Removes the hull where the room looks into the gable. */
function hollow(frame, x, y, from, to) {
    for (let z = from; z >= to; z--) {
        frame.set(x, y, z, "air");
    }
}
