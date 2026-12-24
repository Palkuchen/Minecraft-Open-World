import { fullBlock } from "./styles.js";

const BULGE = 2.4;
const TAPER = 5;
const OVERHANG = 1;
const STRAKE_EVERY = 3;
const RIB_EVERY = 3;
const STEM_LEAN = 2;
const AROUND = [-1, 0, 1].flatMap((dx) => [-1, 0, 1].map((dz) => [dx, dz]));

/** The outline of every plank course, from the eaves up. Sides stand steep at first and close in a round keel. */
function courses({ halfLength, halfWidth, rise, ends }) {
    return Array.from({ length: rise + 1 }, (_, layer) => {
        const part = layer / (rise + 0.6);
        const width = Math.round((halfWidth + OVERHANG) * Math.sqrt(1 - part ** BULGE));
        const length = halfLength + ends - Math.floor(STEM_LEAN * part ** 2);
        const holds = (x, z) => Math.abs(x) <= length && Math.abs(z) <= Math.floor(width * (1 - (Math.abs(x) / (length + 1.2)) ** TAPER) ** 0.6 + 0.35);
        return { width, length, holds };
    });
}

/**
 * An upturned boat whose keel runs along the local x axis. `halfLength` and `halfWidth` reach to the walls,
 * `z` is the middle line and `y` the lowest layer of the roof.
 */
export function buildHullRoof(frame, { z: middle, y: eaves, halfLength, halfWidth, rise = halfWidth + 1, style, ends = 2, ribs = true }) {
    const layers = courses({ halfLength, halfWidth, rise, ends });
    layers.forEach((course, layer) => {
        const above = layers[layer + 1] ?? { holds: () => false };
        const wood = layer % STRAKE_EVERY === 1 ? style.shade : style.roof;
        for (let x = -course.length; x <= course.length; x++) {
            for (let z = -course.width; z <= course.width; z++) {
                const place = [x, eaves + layer, middle + z];
                if (course.holds(x, z) && AROUND.some(([dx, dz]) => !above.holds(x + dx, z + dz))) {
                    frame.set(...place, plankAt(course, above, x, z, wood));
                }
            }
        }
    });
    layKeel(frame, layers, { middle, eaves, style });
    if (ribs) {
        setRibs(frame, layers, { middle, eaves, halfLength, halfWidth, style });
    }
}

/** A free edge becomes a stair that climbs towards the keel. Behind the stem it stays a plank, or the sky would shine through. */
function plankAt(course, above, x, z, wood) {
    const [outX, outZ] = [Math.sign(x), Math.sign(z)];
    if (z === 0 || above.holds(x, z)) {
        return fullBlock(wood);
    }
    if (outZ !== 0 && !course.holds(x, z + outZ)) {
        return `${wood}_stairs[facing=${outZ > 0 ? "north" : "south"}]`;
    }
    if (outX !== 0 && !course.holds(x + outX, z)) {
        return `${wood}_stairs[facing=${outX > 0 ? "west" : "east"}]`;
    }
    return fullBlock(wood);
}

/** The keel lies on the ridge, runs down both stems and ends in a short horn. */
function layKeel(frame, layers, { middle, eaves, style }) {
    const top = layers.length;
    const { length } = layers[top - 1];
    for (let x = -length; x <= length; x++) {
        frame.set(x, eaves + top, middle, `${style.keel}[axis=x]`);
    }
    for (const side of [-1, 1]) {
        layers.forEach((course, layer) => {
            frame.set(side * (course.length + 1), eaves + layer, middle, `${style.keel}[axis=y]`);
        });
        frame.set(side * (length + 1), eaves + top, middle, `${style.keel}[axis=y]`);
        frame.set(side * (length + 1), eaves + top + 1, middle, `${style.wood}_slab`);
    }
}

/** Ribs under the planks, seen from the room below. */
function setRibs(frame, layers, { middle, eaves, halfLength, halfWidth, style }) {
    for (let x = -halfLength + 2; x <= halfLength - 2; x += RIB_EVERY) {
        for (let z = -halfWidth + 1; z < halfWidth; z++) {
            const roof = layers.findIndex((_, layer) => !frame.isAir(x, eaves + layer, middle + z));
            if (roof > 1) {
                frame.set(x, eaves + roof - 1, middle + z, `${style.frame}[axis=z]`);
            }
        }
    }
}
