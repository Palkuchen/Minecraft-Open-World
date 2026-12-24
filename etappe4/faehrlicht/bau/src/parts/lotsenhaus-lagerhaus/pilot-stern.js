import { COPPER, PILOT } from "./pilot-plan.js";
import { put } from "../gasthaus-garkueche/pieces.js";

const { half, middle, upper, eaves, stern } = PILOT;
const NEAR = -half - 1;
const FAR = -half - 2;
const MULLIONS = [stern.from + 1, middle, stern.to - 1];

/** The end above the square looks like the stern of a ship: a glazed gallery on three brackets. */
export function buildStern(frame, { wood, frame: post }) {
    const isOuter = (z) => z > stern.from && z < stern.to;
    for (let z = stern.from; z <= stern.to; z++) {
        const x = isOuter(z) ? FAR : NEAR;
        const isPost = MULLIONS.includes(z) || !isOuter(z);
        frame.set(NEAR, upper, z, `${wood}_planks`);
        frame.set(x, upper, z, isOuter(z) ? `${COPPER}_stairs[facing=east,half=top]` : `${post}[axis=y]`);
        frame.set(x, upper + 1, z, isPost ? `${post}[axis=y]` : "calcite");
        frame.fill([x, upper + 2, z], [x, eaves - 2, z], isPost ? `${post}[axis=y]` : "glass_pane");
        frame.set(x, eaves - 1, z, `${post}[axis=z]`);
        for (let y = eaves; isOuter(z) && y < eaves + 1; y++) {
            frame.setIfAir(NEAR, y, z, `${wood}_planks`);
        }
        if (isOuter(z)) {
            frame.fill([-half, upper + 1, z], [-half, eaves - 1, z], "air");
        }
    }
    for (const z of [stern.from, middle, stern.to]) {
        put(frame, [
            [NEAR, upper - 1, z, `${wood}_stairs[facing=east,half=top]`],
            [NEAR, upper - 2, z, `${wood}_trapdoor[facing=west,half=top,open=true]`],
        ]);
    }
    frame.set(FAR - 1, eaves - 1, middle, "lantern[hanging=true]");
}
