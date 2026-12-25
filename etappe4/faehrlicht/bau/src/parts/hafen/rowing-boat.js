import { wet } from "./timber.js";

const OAR = 3;

/**
 * A small open boat along the local x axis with its bow to the west. `y` is the layer that lies in the water.
 * The sides are thin boards, so there is room to sit inside.
 */
export function layRowingBoat(frame, y, { half, wood, trim, benches = [], oars = null }) {
    for (let x = -half; x <= half; x++) {
        const isEnd = Math.abs(x) === half;
        frame.set(x, y, 0, isEnd ? wet(`${wood}_stairs[facing=${x < 0 ? "east" : "west"},half=top]`) : `${wood}_planks`);
        if (isEnd) {
            frame.set(x, y + 1, 0, `${trim}_stairs[facing=${x < 0 ? "west" : "east"}]`);
            continue;
        }
        for (const [side, inward, outward] of [[-1, "south", "north"], [1, "north", "south"]]) {
            frame.set(x, y, side, wet(`${wood}_stairs[facing=${inward},half=top]`));
            const isShoulder = Math.abs(x) === half - 1;
            frame.set(x, y + 1, side, isShoulder ? `${trim}_stairs[facing=${outward}]` : `${trim}_trapdoor[facing=${inward},open=true]`);
        }
    }
    benches.forEach((x) => frame.set(x, y + 1, 0, `${trim}_slab`));
    if (oars !== null) {
        for (const side of [-1, 1]) {
            frame.fill([oars, y + 1, side], [oars, y + 1, side * OAR], `${wood}_fence`);
            frame.set(oars, y, side * OAR, wet(`${trim}_trapdoor[facing=${side < 0 ? "south" : "north"},open=true]`));
        }
    }
}
