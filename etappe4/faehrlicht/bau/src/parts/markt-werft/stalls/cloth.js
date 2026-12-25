import { DECK } from "../site.js";

const PLACE = [-53, DECK, 39];
const HALF = 3;
const BACK = -4;
const MIDDLE = BACK / 2;
const EAVES = 4;
const LENGTHS = ["orange_wool", "white_wool", "cyan_wool", "yellow_wool", "brown_wool"];

/** A striped tent with a pole through its tip. Long cloths hang down at the back and at the sides. */
export function buildClothStall(canvas) {
    const frame = canvas.facing("north", PLACE);
    for (const x of [-HALF, HALF]) {
        for (const z of [0, BACK]) {
            frame.fill([x, 1, z], [x, EAVES - 1, z], "stripped_oak_log[axis=y]");
        }
    }
    pitchTent(frame);
    hangCloth(frame);
    layGoods(frame);
    return [{ name: "hinter dem Stoffstand", at: frame.toWorld(0, 1, -2) }];
}

const stripe = (place) => (place % 2 === 0 ? "yellow_wool" : "white_wool");

/** Rings of cloth, each one step higher and one step smaller. */
function pitchTent(frame) {
    for (let step = 0; step < 3; step++) {
        const [wide, deep] = [HALF + 1 - step, 1 - MIDDLE - step];
        for (let x = -wide; x <= wide; x++) {
            for (const side of [-1, 1]) {
                frame.set(x, EAVES + step, MIDDLE + side * deep, `${stripe(x)}_stairs[facing=${side > 0 ? "north" : "south"}]`);
            }
        }
        for (let z = 1 - deep; z < deep; z++) {
            for (const side of [-1, 1]) {
                frame.set(side * wide, EAVES + step, MIDDLE + z, `${stripe(z + HALF + 1)}_stairs[facing=${side > 0 ? "west" : "east"}]`);
            }
        }
    }
    frame.fill([-HALF, EAVES, 0], [HALF, EAVES, 0], "stripped_oak_log[axis=x]");
    frame.fill([-HALF, EAVES, BACK], [HALF, EAVES, BACK], "stripped_oak_log[axis=x]");
    for (const side of [-1, 1]) {
        frame.fill([1 - HALF, EAVES + 1, MIDDLE + side], [HALF - 1, EAVES + 1, MIDDLE + side], "stripped_oak_log[axis=x]");
        frame.set(side * (HALF - 1), EAVES + 1, MIDDLE, "stripped_oak_log[axis=z]");
    }
    const top = EAVES + 3;
    for (let x = -1; x <= 1; x++) {
        frame.set(x, top - 1, MIDDLE, "white_wool");
        frame.set(x, top, MIDDLE, x === 0 ? "yellow_wool" : `yellow_wool_stairs[facing=${x < 0 ? "east" : "west"}]`);
    }
    frame.fill([0, top + 1, MIDDLE], [0, top + 2, MIDDLE], "spruce_fence");
    frame.set(0, top - 2, MIDDLE, "lantern[hanging=true]");
}

function hangCloth(frame) {
    LENGTHS.forEach((cloth, index) => {
        const x = index - 2;
        frame.fill([x, x % 2 === 0 ? 1 : 2, BACK], [x, EAVES - 1, BACK], cloth);
        if (x % 2 !== 0) {
            frame.set(x, 1, BACK, "barrel[facing=north]");
        }
    });
    for (const side of [-HALF, HALF]) {
        frame.fill([side, EAVES, -1], [side, EAVES, BACK + 1], "stripped_oak_log[axis=z]");
        frame.fill([side, 2, BACK + 1], [side, EAVES - 1, BACK + 1], side < 0 ? "cyan_wool" : "orange_wool");
        frame.set(side, 1, BACK + 1, `${side < 0 ? "cyan" : "orange"}_wool_slab[type=top]`);
        frame.set(side, EAVES - 1, -1, `${side < 0 ? "cyan" : "orange"}_wool_stairs[facing=north,half=top]`);
    }
}

/** Rolls stand on the left, folded cloth lies on the table to the right. */
function layGoods(frame) {
    frame.fill([1, 1, 0], [2, 1, 0], "oak_planks");
    frame.set(1, 2, 0, "white_wool_slab");
    frame.set(2, 2, 0, "cyan_wool_slab");
    frame.fill([1, 1, 1], [2, 1, 1], "birch_trapdoor[facing=south,half=bottom,open=true]");
    frame.set(-2, 1, 0, "orange_wool");
    frame.set(-2, 2, 0, "orange_wool");
    frame.set(-1, 1, 0, "light_gray_wool");
    frame.set(-2, 1, 1, "yellow_wool_slab");
    frame.set(-HALF, 1, 1, "barrel[facing=up,open=true]");
    frame.set(2, 1, -2, "loom[facing=west]");
    frame.set(2, 1, -3, "barrel[facing=up]");
    frame.set(2, 2, -3, "brown_wool_slab");
    frame.set(-2, 1, -2, "oak_slab[type=top]");
    frame.set(-2, 1, -3, "oak_slab[type=top]");
    frame.set(-2, 2, -3, "white_wool");
    frame.set(-2, 2, -2, "yellow_wool_slab");
}
