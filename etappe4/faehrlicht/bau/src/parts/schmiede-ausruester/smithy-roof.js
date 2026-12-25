import { fullBlock } from "../../kit/styles.js";
import { ARCH, BACK, BEAM, EAVES, HALF, POST, PARTITION, STYLE } from "./smithy-plan.js";

const MIDDLE = BACK / 2;
const MAIN_WIDTH = 7;
const GABLE_WIDTH = 5;
const GABLE_FRONT = 2;
const RIDGE = "tuff_brick_slab";
const { wood, tiles } = STYLE;

const mainRise = (z) => MAIN_WIDTH - Math.abs(z - MIDDLE);
const gableRise = (x, z) => (z >= MIDDLE && z <= GABLE_FRONT ? GABLE_WIDTH - Math.abs(x - ARCH.x) : -1);

/** Height of the tiles above a cell, 0 at the eaves. */
export const rise = (x, z) => Math.max(mainRise(z), gableRise(x, z));

/** A long gable along the street and a second one across it over the arch of the forge. */
export function buildSmithyRoof(frame) {
    for (let x = -HALF - 1; x <= HALF + 1; x++) {
        for (let z = BACK - 1; z <= GABLE_FRONT; z++) {
            if (rise(x, z) >= 0) {
                layTile(frame, x, z);
            }
        }
    }
    closeGables(frame);
}

function layTile(frame, x, z) {
    const height = rise(x, z);
    const y = EAVES + height;
    const isGable = gableRise(x, z) > mainRise(z);
    const uphill = isGable ? (x > ARCH.x ? "west" : "east") : z > MIDDLE ? "north" : "south";
    const isRidge = isGable ? x === ARCH.x : z === MIDDLE;
    const isVerge = isGable ? z === GABLE_FRONT : Math.abs(x) === HALF + 1;
    const material = isVerge ? wood : tiles;
    if (isRidge) {
        frame.set(x, y, z, fullBlock(material));
        frame.set(x, y + 1, z, isVerge ? `${wood}_slab` : RIDGE);
        frame.set(x, y - 1, z, fullBlock(wood));
        return;
    }
    frame.set(x, y, z, `${material}_stairs[facing=${uphill}]`);
    if (height > 0) {
        const downhill = { north: "south", south: "north", east: "west", west: "east" }[uphill];
        frame.set(x, y - 1, z, isVerge ? `${wood}_stairs[facing=${downhill},half=top]` : fullBlock(wood));
    }
}

/** Walls between the beam and the tiles: both ends, the partition and the triangle over the arch. */
function closeGables(frame) {
    for (const x of [-HALF, PARTITION, HALF]) {
        for (let z = BACK; z <= 0; z++) {
            for (let y = EAVES; y < EAVES + rise(x, z) - 1; y++) {
                const isBeam = y === EAVES + 3;
                frame.set(x, y, z, z === MIDDLE ? POST : isBeam ? `${STYLE.frame}[axis=z]` : STYLE.wall[0]);
            }
        }
    }
    for (const x of [-HALF, HALF]) {
        frame.fill([x, EAVES + 1, MIDDLE - 1], [x, EAVES + 2, MIDDLE + 1], (_, y, z) => (z === MIDDLE ? "glass_pane" : POST));
    }
    for (let x = ARCH.x - GABLE_WIDTH + 1; x < ARCH.x + GABLE_WIDTH; x++) {
        for (let y = EAVES; y < EAVES + rise(x, 0) - 1; y++) {
            frame.set(x, y, 0, y === EAVES + 3 ? BEAM : STYLE.wall[0]);
        }
    }
}
