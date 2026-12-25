import { BOAT, DECK, SEA, isOverWater, lanternPole, pile, wet } from "./site.js";

const STAGE = { west: -60, east: -33, north: -50, south: -34 };
const RAILS = [BOAT.z - 2, BOAT.z + 2];
const SLIP = { west: -52, half: 3 };
const RAMP_LENGTH = 5;
const PILE_EVERY = 5;
const JOIST_EVERY = 4;

/** A stage on piles around the boat. Two greased rails run under the keel and down into the water. */
export function buildSlip(canvas) {
    for (let x = STAGE.west; x <= STAGE.east; x++) {
        for (let z = STAGE.north; z <= STAGE.south; z++) {
            const isSlip = x >= SLIP.west && Math.abs(z - BOAT.z) <= SLIP.half;
            if (isOverWater(x, z) || isSlip) {
                canvas.set(x, DECK, z, boardAt(x, z));
            }
            if (canvas.isAir(x, DECK - 1, z)) {
                layFrame(canvas, x, z);
            }
        }
    }
    layRamp(canvas);
    lanternPole(canvas, [STAGE.east, DECK, STAGE.north], [-1, 0]);
    lanternPole(canvas, [STAGE.east, DECK, STAGE.south], [-1, 0]);
    for (const x of [-42, -37]) {
        canvas.set(x, DECK + 1, STAGE.south, "stripped_dark_oak_log[axis=y]");
        canvas.set(x, DECK + 2, STAGE.south, "dark_oak_pressure_plate");
    }
    canvas.fill([-41, DECK + 1, STAGE.south], [-38, DECK + 1, STAGE.south], "iron_chain[axis=x]");
}

function boardAt(x, z) {
    if (RAILS.includes(z) && x >= SLIP.west) {
        return "stripped_dark_oak_log[axis=x]";
    }
    if (x === STAGE.east || ((z === STAGE.north || z === STAGE.south) && isOverWater(x, z))) {
        return `stripped_dark_oak_log[axis=${x === STAGE.east ? "z" : "x"}]`;
    }
    if (x % JOIST_EVERY === 0) {
        return "stripped_spruce_log[axis=z]";
    }
    return "spruce_planks";
}

function layFrame(canvas, x, z) {
    const [isRow, isLine] = [(x - STAGE.east) % PILE_EVERY === 0, (z - BOAT.z) % (PILE_EVERY - 1) === 0];
    if (isRow && isLine) {
        pile(canvas, x, z);
    } else if (isRow) {
        canvas.set(x, DECK - 1, z, "stripped_spruce_log[axis=z]");
    } else if (isLine) {
        canvas.set(x, DECK - 1, z, "spruce_log[axis=x]");
    }
}

/** Half a step down per block, until the water carries the boat. */
function layRamp(canvas) {
    for (let step = 0; step < RAMP_LENGTH; step++) {
        const x = STAGE.east + 1 + step;
        const y = DECK - Math.floor((step + 1) / 2);
        for (let z = BOAT.z - SLIP.half; z <= BOAT.z + SLIP.half; z++) {
            const wood = RAILS.includes(z) ? "dark_oak" : "spruce";
            const state = step % 2 === 0 ? `${wood}_slab` : `${wood}_planks`;
            canvas.set(x, y, z, y <= SEA && step % 2 === 0 ? wet(state) : state);
            if (y > SEA && canvas.isAir(x, y - 1, z)) {
                canvas.set(x, y - 1, z, step % 2 === 0 ? "spruce_slab[type=top]" : "stripped_spruce_log[axis=z]");
            }
        }
        if (step === 2) {
            RAILS.forEach((z) => pile(canvas, x, z, y - 1));
        }
    }
}
