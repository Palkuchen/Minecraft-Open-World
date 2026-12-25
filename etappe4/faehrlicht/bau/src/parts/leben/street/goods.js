import { LEVELS, toPolar } from "../../../../../entwurf/src/plan.js";
import { isStreet, levelAt } from "../../../../../entwurf/src/relief.js";
import { barrels, bench, cairn, cart, flowerBoat, flowerTub, netRack, woodStack } from "../pieces.js";
import { dice } from "../random.js";
import { OPPOSITE, besideStreet, isWalkway, lengthOf, towardsStreet } from "./arc.js";

const SPACING = 7;
const SHARE = 0.72;
const SHIFTS = [0, 1, -1, 2, -2, 3, -3];
const SEED = 730;
const FLOOR = [0, 0, 0];

const BY_LEVEL = [
    { wood: "spruce", outside: ["net", "barrels", "bench", "crates", "cart"], inside: ["barrels", "bench", "crates", "net"] },
    { wood: "oak", outside: ["tub", "barrels", "bench", "wood", "cart"], inside: ["view", "tub", "view", "boat"] },
    { wood: "dark_oak", outside: ["tub", "bench", "barrels", "wood", "cart", "tub"], inside: ["bench", "tub", "barrels"] },
    { wood: "spruce", outside: ["tub", "bench", "wood", "boat", "barrels"], inside: ["bench", "tub", "barrels"] },
];

const PIECES = {
    net: (frame, options) => netRack(frame, [-2, 0, 0], { wide: 3, ...options }),
    barrels: (frame) => barrels(frame, FLOOR, { top: "potted_fern" }),
    crates: (frame) => crates(frame),
    bench: (frame, options) => bench(frame, FLOOR, options),
    view: (frame, options) => bench(frame, FLOOR, options),
    cart: (frame, options) => cart(frame, FLOOR, options),
    tub: (frame, options) => flowerTub(frame, FLOOR, options),
    wood: (frame, options) => woodStack(frame, [-1, 0, 0], options),
    boat: (frame, options) => flowerBoat(frame, FLOOR, options),
    hull,
    pots,
    cairn: (frame) => cairn(frame, FLOOR),
};

/** A rowing boat turned over, its keel up. */
function hull(frame) {
    for (let x = -2; x <= 2; x++) {
        const isEnd = Math.abs(x) === 2;
        frame.set(x, 1, 0, isEnd ? `oak_stairs[facing=${x < 0 ? "east" : "west"}]` : "spruce_planks");
        if (!isEnd) {
            frame.set(x, 1, 1, "spruce_stairs[facing=north]");
            frame.set(x, 1, -1, "spruce_stairs[facing=south]");
            frame.set(x, 2, 0, "oak_slab");
        }
    }
}

/** Lobster pots with a float on top. */
function pots(frame) {
    frame.fill([-1, 1, 0], [1, 1, 0], "composter[level=0]");
    frame.set(0, 2, 0, "composter[level=0]");
    frame.set(1, 2, 0, "orange_wool_slab");
    frame.set(-1, 1, 1, "brown_carpet");
}

function crates(frame) {
    frame.fill([-1, 1, 0], [1, 1, 0], "barrel[facing=south]");
    frame.set(-1, 2, 0, "barrel[facing=up]");
    frame.set(0, 2, 0, "barrel[facing=south]");
    frame.set(1, 2, 0, "white_wool_slab");
}

/** What people leave beside the road, always at the kerb and never on the way. */
export function putStreetGoods(site) {
    LEVELS.forEach((_, index) => {
        const length = lengthOf(index);
        for (const side of [1, -1]) {
            for (let step = Math.ceil(-length / SPACING); step <= length / SPACING; step++) {
                const roll = dice(step, index * 2 + side, SEED);
                const { wood, outside, inside } = BY_LEVEL[index];
                const kind = roll.pick(side > 0 ? outside : inside);
                const along = step * SPACING + roll.between(-2, 2);
                const spots = [5.2, 4.4, 3.8, 3].flatMap((kerb) => SHIFTS.map((shift) => besideStreet(index, along + shift, side * kerb)));
                if (roll.next() < SHARE) {
                    spots.some(([x, z]) => put(site, index, kind, wood, x, z));
                }
            }
        }
    });
}

function put(site, index, kind, wood, x, z) {
    const { ground } = LEVELS[index];
    if (levelAt(x, z) !== index || site.isOnAxis(x, z, 1) || site.isSecret(x, z, 1)) {
        return false;
    }
    const facing = towardsStreet(index, x, z);
    const draft = site.draft();
    PIECES[kind](draft.facing(kind === "view" ? OPPOSITE[facing] : facing, [x, ground, z]), { wood });
    const isAtKerb = draft.columns().every(([cellX, cellZ]) => site.ground(cellX, cellZ) === ground && !isWalkway(cellX, cellZ));
    return isAtKerb && site.build(draft);
}

const QUAY_KINDS = ["net", "crates", "hull", "barrels", "pots", "cart", "crates", "hull", "barrels", "pots"];
const QUAY_GAP = 5.5;

/** Fishing gear and cargo on the wide ends of the quay, with room to walk in between. */
export function loadQuay(site) {
    const { ground, inner, outer, reach } = LEVELS[0];
    const placed = [];
    for (let x = -outer; x <= -18; x++) {
        for (let z = -outer; z <= outer; z++) {
            const { radius, angle } = toPolar(x, z);
            const isAside = radius > inner + 4 && Math.abs(angle) < reach && Math.abs(angle) > 32 && !isStreet(x, z, 1);
            const isFar = placed.every(([otherX, otherZ]) => Math.hypot(otherX - x, otherZ - z) > QUAY_GAP);
            const roll = dice(x, z, SEED + 5);
            if (!isAside || !isFar || roll.next() > 0.3) {
                continue;
            }
            const kind = QUAY_KINDS[placed.length % QUAY_KINDS.length];
            const draft = site.draft();
            PIECES[kind](draft.facing(roll.pick(["south", "west", "north", "east"]), [x, ground, z]), {});
            const isFlat = draft.columns().every(([cellX, cellZ]) => site.ground(cellX, cellZ) === ground && !isStreet(cellX, cellZ));
            if (isFlat && site.build(draft)) {
                placed.push([x, z]);
            }
        }
    }
}
