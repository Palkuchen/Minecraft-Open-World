import { LEVELS, PIER } from "../../../../entwurf/src/plan.js";
import { DECK, SEA, chance, lanternPole, pile, rope } from "./timber.js";

const FRAME_EVERY = 8;
const CROSS_EVERY = 4;
const START = -LEVELS[0].inner + 1;
const HEAD = { west: PIER.to - 5, half: 5 };
const EDGE = PIER.halfWidth + 1;
const WORN = 0.06;
const RAGGED = 0.3;
const GRAIN = 311;

export function buildPier(canvas) {
    layJetty(canvas);
    layHead(canvas);
    furnishHead(canvas);
    return [
        { name: "Pierkopf", at: [PIER.to, DECK + 1, 0] },
        { name: "Platz des Fährmanns", at: [-16, DECK + 1, 0] },
        { name: "Pier, Anfang", at: [START, DECK + 1, 0] },
    ];
}

/** Cross boards between two long edge beams, a frame every eighth block. */
function layJetty(canvas) {
    for (let x = START; x < HEAD.west; x++) {
        const isFrame = (PIER.to - x) % FRAME_EVERY === 0;
        for (let z = -PIER.halfWidth; z <= PIER.halfWidth; z++) {
            const isEdge = Math.abs(z) === PIER.halfWidth;
            canvas.set(x, DECK, z, isEdge ? "stripped_dark_oak_log[axis=x]" : board(x, z, isFrame));
        }
        for (const side of [-1, 1]) {
            canvas.set(x, DECK - 1, side, "spruce_log[axis=x]");
            if (isFrame) {
                setFrame(canvas, x, side);
            } else if (chance(x, side, GRAIN) < RAGGED) {
                canvas.set(x, DECK, side * EDGE, "spruce_slab[type=top]");
            }
        }
        if (isFrame) {
            canvas.fill([x, DECK - 1, -PIER.halfWidth], [x, DECK - 1, PIER.halfWidth], "stripped_spruce_log[axis=z]");
        }
    }
    for (let post = PIER.to - 2 * FRAME_EVERY; post > START + FRAME_EVERY; post -= 2 * FRAME_EVERY) {
        rope(canvas, [post - FRAME_EVERY + 1, DECK + 1, EDGE], [post - 1, DECK + 1, EDGE]);
        rope(canvas, [post + 1, DECK + 1, -EDGE], [post + FRAME_EVERY - 1, DECK + 1, -EDGE]);
    }
}

function board(x, z, isFrame) {
    if (isFrame || (PIER.to - x) % CROSS_EVERY === 0) {
        return "stripped_spruce_log[axis=z]";
    }
    return chance(x, Math.sign(z) + 5, GRAIN) < WORN ? "oak_planks" : "spruce_planks";
}

function setFrame(canvas, x, side) {
    const z = side * EDGE;
    pile(canvas, x, z);
    lanternPole(canvas, [x, DECK, z], [0, side]);
    for (const [dx, facing] of [[-1, "east"], [1, "west"]]) {
        canvas.set(x + dx, DECK - 1, z, `spruce_stairs[facing=${facing},half=top]`);
        canvas.setIfAir(x + dx, DECK, z, "spruce_slab[type=top]");
    }
}

const isCut = (x, z) => Math.abs(z) === HEAD.half && (x === HEAD.west || x === PIER.to);

function layHead(canvas) {
    for (let x = HEAD.west; x <= PIER.to; x++) {
        for (let z = -HEAD.half; z <= HEAD.half; z++) {
            if (isCut(x, z)) {
                continue;
            }
            const isRim = Math.abs(z) === HEAD.half || x === PIER.to || (x === HEAD.west && Math.abs(z) > PIER.halfWidth);
            const isLong = Math.abs(z) === HEAD.half;
            canvas.set(x, DECK, z, isRim ? `stripped_dark_oak_log[axis=${isLong ? "x" : "z"}]` : headBoard(x, z));
            if (Math.abs(z) % 4 === 0) {
                canvas.set(x, DECK - 1, z, "spruce_log[axis=x]");
            }
        }
    }
    for (const side of [-1, 1]) {
        for (const x of [HEAD.west, PIER.to]) {
            pile(canvas, x, side * HEAD.half, DECK + 1);
            canvas.fill([x, DECK - 1, 0], [x, DECK - 1, side * (HEAD.half - 1)], "stripped_spruce_log[axis=z]");
            pile(canvas, x, side * 2, DECK - 1);
        }
        lanternPole(canvas, [HEAD.west, DECK + 1, side * HEAD.half], [0, side], 3);
        lanternPole(canvas, [PIER.to, DECK + 1, side * HEAD.half], [0, side], 3);
    }
}

/** Four fields of long boards around a cross of beams. */
function headBoard(x, z) {
    if (z === 0) {
        return "stripped_spruce_log[axis=x]";
    }
    return Math.abs(z) === 3 ? "oak_planks" : "spruce_planks";
}

function furnishHead(canvas) {
    for (let x = -14; x <= -12; x++) {
        canvas.set(x, DECK + 1, -4, "spruce_stairs[facing=north]");
    }
    canvas.set(-15, DECK + 1, -4, "spruce_trapdoor[facing=west,open=true]");
    canvas.set(-11, DECK + 1, -4, "spruce_trapdoor[facing=east,open=true]");
    canvas.set(-11, DECK + 1, -5, "potted_fern");
    canvas.set(-14, DECK + 1, 4, "barrel[facing=up]");
    canvas.set(-13, DECK + 1, 4, "barrel[facing=north]");
    canvas.set(-14, DECK + 2, 4, "barrel[facing=east]");
    canvas.set(-12, DECK + 1, 4, "composter[level=0]");
    canvas.set(-14, DECK + 1, 3, "stripped_oak_wood");
    canvas.set(-14, DECK + 2, 3, "orange_carpet");
    for (const side of [-1, 1]) {
        canvas.set(PIER.to, DECK + 1, side * 3, "stripped_dark_oak_log[axis=y]");
        canvas.set(PIER.to, DECK + 2, side * 3, "dark_oak_pressure_plate");
    }
    canvas.fill([HEAD.west, SEA + 1, -3], [HEAD.west, SEA + 1, -3], "spruce_log[axis=z]");
}
