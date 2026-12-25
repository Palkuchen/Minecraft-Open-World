import { DECK, FEET, MARKET, isOverWater, lanternPole, pile } from "./site.js";

const EDGE = MARKET.radius + 0.4;
const REACH = MARKET.radius + 1;
const RING = { from: 4.6, to: 5.6 };
const JOIST_EVERY = 4;
const PILE_EVERY = 5;
const POST_ANGLE = 24;
/** Lamps on both sides of the wide way in from the quay, outside of its road. */
const ENTRY_LAMPS = [{ dx: -6, dz: 9, arm: [0, -1] }, { dx: -10, dz: 1, arm: [0, 1] }];
const AROUND = [-1, 0, 1].flatMap((dx) => [-1, 0, 1].map((dz) => [dx, dz]));

const holds = (dx, dz) => Math.hypot(dx, dz) <= EDGE;
const isRim = (dx, dz) => holds(dx, dz) && AROUND.some(([x, z]) => !holds(dx + x, dz + z));

export function buildDeck(canvas) {
    for (let dx = -REACH; dx <= REACH; dx++) {
        for (let dz = -REACH; dz <= REACH; dz++) {
            if (holds(dx, dz)) {
                layBoard(canvas, dx, dz);
            }
        }
    }
    setPosts(canvas);
    ENTRY_LAMPS.forEach(({ dx, dz, arm }) => lanternPole(canvas, [MARKET.x + dx, DECK, MARKET.z + dz], arm));
    return [{ name: "Marktdeck, Mitte", at: [MARKET.x, FEET, MARKET.z + 3] }];
}

function layBoard(canvas, dx, dz) {
    const [x, z] = [MARKET.x + dx, MARKET.z + dz];
    canvas.set(x, DECK, z, boardAt(dx, dz));
    if (canvas.isAir(x, DECK - 1, z)) {
        layFrame(canvas, dx, dz);
    }
    if (isRim(dx, dz) && isOverWater(x, z)) {
        canvas.set(x, FEET, z, "dark_oak_fence");
    }
}

/** Long boards between joists, a dark curb and a dark ring around the middle. */
function boardAt(dx, dz) {
    const distance = Math.hypot(dx, dz);
    if (isRim(dx, dz)) {
        return `stripped_dark_oak_log[axis=${Math.abs(dx) > Math.abs(dz) ? "z" : "x"}]`;
    }
    if (distance > RING.from && distance <= RING.to) {
        return "dark_oak_planks";
    }
    if (dz % JOIST_EVERY === 0) {
        return "stripped_spruce_log[axis=x]";
    }
    return "spruce_planks";
}

/** What one sees from a boat: beams both ways on rows of piles. */
function layFrame(canvas, dx, dz) {
    const [x, z] = [MARKET.x + dx, MARKET.z + dz];
    if (dx % PILE_EVERY === 0 && dz % PILE_EVERY === 0) {
        pile(canvas, x, z);
    } else if (dx % PILE_EVERY === 0) {
        canvas.set(x, DECK - 1, z, "stripped_spruce_log[axis=z]");
    } else if (dz % PILE_EVERY === 0) {
        canvas.set(x, DECK - 1, z, "spruce_log[axis=x]");
    } else if (isRim(dx, dz)) {
        canvas.set(x, DECK - 1, z, "dark_oak_slab[type=top]");
    }
}

/** Thick posts in the railing carry the light, so the deck stays free. */
function setPosts(canvas) {
    for (let angle = 0; angle < 360; angle += POST_ANGLE) {
        const turn = (angle * Math.PI) / 180;
        const x = MARKET.x + Math.round((MARKET.radius - 0.1) * Math.cos(turn));
        const z = MARKET.z + Math.round((MARKET.radius - 0.1) * Math.sin(turn));
        if (isOverWater(x, z)) {
            pile(canvas, x, z, FEET);
            canvas.set(x, FEET + 1, z, (angle / POST_ANGLE) % 2 === 0 ? "lantern" : "spruce_slab");
        }
    }
}
