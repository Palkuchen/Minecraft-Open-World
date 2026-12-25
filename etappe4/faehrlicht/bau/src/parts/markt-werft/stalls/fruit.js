import { DECK, FEET } from "../site.js";

const PLACE = [-59, DECK, 25];
const [LEFT, RIGHT] = [-4, 2];
const BACK = -4;
const RIDGE = BACK / 2;
const EAVES = 4;
/** Front row and the higher row behind it. A letter stands for one crate. */
const CRATES = { m: "melon", p: "pumpkin", o: "orange_concrete", h: "honeycomb_block", g: "moss_block", l: "lime_terracotta" };
const FRONT = { [-3]: "o", [-2]: "m", [-1]: "l", 1: "p" };
const HIGH = { [-3]: "h", [-2]: "g" };

/** A striped gable over crates that lean towards the customers. */
export function buildFruitStall(canvas) {
    const frame = canvas.facing("east", PLACE);
    for (const x of [LEFT, RIGHT]) {
        for (const z of [0, BACK]) {
            frame.fill([x, 1, z], [x, EAVES, z], "stripped_spruce_log[axis=y]");
        }
        frame.fill([x, EAVES, BACK + 1], [x, EAVES, -1], "stripped_spruce_log[axis=z]");
        frame.fill([x, EAVES + 1, RIDGE], [x, EAVES + 2, RIDGE], "stripped_spruce_log[axis=y]");
        frame.set(x, EAVES + 1, RIDGE + 1, "spruce_stairs[facing=north]");
        frame.set(x, EAVES + 1, RIDGE - 1, "spruce_stairs[facing=south]");
    }
    layRoof(frame);
    fillCrates(frame);
    buildBack(frame);
    return [{ name: "Obststand, Platz des Händlers", at: [PLACE[0], FEET, PLACE[2]] }, { name: "hinter dem Obststand", at: frame.toWorld(-1, 1, -2) }];
}

function layRoof(frame) {
    for (let x = LEFT - 1; x <= RIGHT + 1; x++) {
        const cloth = (x - LEFT) % 2 === 0 ? "orange_wool" : "white_wool";
        for (let step = 0; step <= -RIDGE; step++) {
            frame.set(x, EAVES + step, 1 - step, `${cloth}_stairs[facing=north]`);
            frame.set(x, EAVES + step, BACK - 1 + step, `${cloth}_stairs[facing=south]`);
        }
        frame.set(x, EAVES - RIDGE + 1, RIDGE, `${cloth}_slab`);
        frame.set(x, EAVES - RIDGE, RIDGE, x < LEFT || x > RIGHT ? "stripped_spruce_log[axis=x]" : cloth);
    }
    frame.set(0, EAVES - RIDGE, RIDGE, "spruce_planks");
    frame.set(0, EAVES - RIDGE - 1, RIDGE, "iron_chain[axis=y]");
    frame.set(0, EAVES - RIDGE - 2, RIDGE, "lantern[hanging=true]");
}

function fillCrates(frame) {
    for (const [place, kind] of Object.entries(FRONT)) {
        const x = Number(place);
        frame.set(x, 1, 0, CRATES[kind]);
        frame.set(x, 1, 1, "oak_trapdoor[facing=south,half=bottom,open=true]");
    }
    for (const [place, kind] of Object.entries(HIGH)) {
        const x = Number(place);
        frame.set(x, 1, -1, "spruce_planks");
        frame.set(x, 2, -1, CRATES[kind]);
        frame.set(x, 2, 0, "oak_trapdoor[facing=south,half=bottom,open=true]");
    }
    frame.set(-1, 2, 0, "potted_flowering_azalea_bush");
    frame.set(1, 2, 0, "sea_pickle[pickles=4,waterlogged=false]");
    frame.set(LEFT, 1, 1, "barrel[facing=up,open=true]");
    frame.set(RIGHT, 1, 1, "melon");
    frame.set(1, 1, -2, "barrel[facing=up]");
    frame.set(1, 2, -2, "candle[candles=3,lit=true]");
    frame.set(1, 1, -3, "barrel[facing=south]");
    frame.set(1, 2, -3, "pumpkin");
    frame.set(-3, 1, -3, "composter[level=8]");
}

/** Boards with a flap that is propped open, empty crates in front of it. */
function buildBack(frame) {
    frame.fill([LEFT + 1, 1, BACK], [RIGHT - 1, 1, BACK], "spruce_planks");
    frame.fill([LEFT + 1, EAVES, BACK], [RIGHT - 1, EAVES, BACK], "stripped_spruce_log[axis=x]");
    for (let x = LEFT + 1; x < RIGHT; x++) {
        const isPost = x === -1;
        frame.fill([x, 2, BACK], [x, 3, BACK], isPost ? "stripped_spruce_log[axis=y]" : "air");
        if (!isPost) {
            frame.set(x, 2, BACK, "oak_trapdoor[facing=south,half=bottom,open=true]");
            frame.set(x, 3, BACK - 1, "oak_trapdoor[facing=north,half=top]");
        }
    }
    frame.set(0, 1, BACK - 1, "barrel[facing=north]");
    frame.set(1, 1, BACK - 1, "composter[level=0]");
}
