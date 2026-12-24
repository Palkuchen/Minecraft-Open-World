import { backpack, ropeCoil } from "./goods.js";
import { CLOTH, FRAME, HALF, WALL_TOP, WOOD } from "./outfitter-plan.js";

const AWNING = 4;
const EDGE = 3;
const JIB = 4;

export function buildOutfitterFront(frame) {
    for (const side of [-1, 1]) {
        buildShopWindow(frame, side);
    }
    spreadAwning(frame);
    hangGoods(frame);
    buildJib(frame);
    frame.set(-HALF, 1, 1, "barrel[facing=up]");
    frame.set(-HALF, 2, 1, "potted_azure_bluet");
    frame.set(HALF, 1, 1, "barrel[facing=up]");
    frame.set(HALF, 2, 1, "potted_fern");
}

/** The glass stands in front, the goods lie behind it on a board. */
function buildShopWindow(frame, side) {
    for (let x = 2; x < HALF; x++) {
        frame.set(side * x, 1, 0, "stone_bricks");
        frame.fill([side * x, 2, 0], [side * x, 3, 0], "glass_pane");
        frame.fill([side * x, 2, -1], [side * x, 3, -1], "air");
        frame.set(side * x, 1, -1, `${WOOD}_planks`);
        frame.set(side * x, 1, 1, `${WOOD}_trapdoor[facing=south,half=top]`);
    }
    frame.fill([side * HALF, 1, -1], [side * HALF, 3, -1], `${FRAME}[axis=y]`);
    frame.set(side * 2, 2, -1, side > 0 ? "lantern" : "waxed_copper_lantern");
    frame.set(side * 3, 2, -1, side > 0 ? "orange_wool" : "brown_wool");
    frame.set(side * 3, 3, -1, "white_wool_slab");
    ropeCoil(frame.facing("south", [side * 4, 2, -1]));
    frame.set(side * 5, 2, -1, side > 0 ? "waxed_copper_lantern" : "lantern");
}

/** Sailcloth in stripes, sloping towards the street. */
function spreadAwning(frame) {
    for (let x = -HALF; x <= HALF; x++) {
        const cloth = `${CLOTH[Math.abs(x) % 2]}_wool_slab`;
        frame.set(x, AWNING, 1, `${cloth}[type=top]`);
        frame.set(x, AWNING, 2, cloth);
        frame.set(x, AWNING - 1, EDGE, `${cloth}[type=top]`);
    }
    for (const x of [-HALF, HALF]) {
        frame.fill([x, 1, EDGE], [x, AWNING - 1, EDGE], `${WOOD}_fence`);
    }
}

function hangGoods(frame) {
    for (const side of [-1, 1]) {
        frame.set(side * 5, AWNING - 1, 2, "lantern[hanging=true]");
        frame.set(side * 4, AWNING - 1, 2, "iron_chain");
        frame.set(side * 3, AWNING - 1, 2, "waxed_copper_lantern[hanging=true]");
        frame.set(side * 2, AWNING - 1, 2, "iron_chain");
    }
    clearDoorLamp(frame);
}

/** The lamp every house has beside its door would hide under the awning. */
function clearDoorLamp(frame) {
    frame.fill([1, AWNING - 2, 1], [1, AWNING - 1, 1], "air");
}

/** A jib over the shop carries the mark of the house: a backpack as big as a door. */
function buildJib(frame) {
    frame.fill([JIB - 1, WALL_TOP - 3, 1], [JIB + 1, WALL_TOP - 1, 1], "air");
    frame.fill([JIB - 1, WALL_TOP - 3, 0], [JIB + 1, WALL_TOP - 1, 0], `${WOOD}_planks`);
    frame.fill([JIB, WALL_TOP, 1], [JIB, WALL_TOP, EDGE], `${FRAME}[axis=z]`);
    frame.fill([JIB - 1, WALL_TOP - 1, 2], [JIB + 1, WALL_TOP - 1, 2], "white_wool");
    frame.fill([JIB - 1, WALL_TOP - 3, 2], [JIB + 1, WALL_TOP - 2, 2], "brown_wool");
    const flap = (x, y, wood) => frame.set(x, y, EDGE, `${wood}_trapdoor[facing=south,half=bottom,open=true]`);
    for (let x = JIB - 1; x <= JIB + 1; x++) {
        flap(x, WALL_TOP - 2, "acacia");
    }
    flap(JIB, WALL_TOP - 3, "dark_oak");
}
