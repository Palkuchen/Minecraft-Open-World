import { FERRY } from "../../../../entwurf/src/plan.js";
import { DECK } from "./timber.js";

const FRONT = 14;
const BROAD = 17;
const WINDOW = 18;
const NARROW_HALF = 3;
const ROOF = DECK + 4;
const STERN = FERRY.x + FERRY.halfLength;
const CLIMB = { start: 13, z: 4 };
const AROUND = [-1, 0, 1].flatMap((dx) => [-1, 0, 1].map((dz) => [dx, dz]));

/** The raised stern: narrow in front, so that a stair fits beside it, and as broad as the ship behind. */
export const inCastle = (lines, x, z) => lines.holds(x, DECK, z) && (x >= BROAD || (x >= FRONT && Math.abs(z) <= NARROW_HALF));

export function buildCabin(canvas, lines) {
    const isWall = (x, z) => inCastle(lines, x, z) && AROUND.some(([dx, dz]) => !inCastle(lines, x + dx, z + dz));
    for (let x = FRONT; x <= STERN; x++) {
        for (let z = -FERRY.halfWidth; z <= FERRY.halfWidth; z++) {
            if (inCastle(lines, x, z)) {
                raiseColumn(canvas, x, z, isWall(x, z));
            }
        }
    }
    openFront(canvas);
    openSides(canvas, lines);
    climbToRoof(canvas);
    furnishRoom(canvas);
    furnishRoof(canvas);
    return [
        { name: "Kajüte", at: [18, DECK + 1, 0] },
        { name: "Achterdeck", at: [20, ROOF + 1, 0] },
    ];
}

function raiseColumn(canvas, x, z, isWall) {
    canvas.set(x, ROOF, z, isWall ? `stripped_dark_oak_log[axis=${x === FRONT || x === STERN ? "z" : "x"}]` : "oak_planks");
    if (!isWall) {
        return;
    }
    const isPost = (x === FRONT && [1, NARROW_HALF].includes(Math.abs(z))) || ([BROAD, 20].includes(x) && Math.abs(z) >= 4) || (x === STERN && Math.abs(z) >= 3);
        for (let y = DECK + 1; y < ROOF; y++) {
        canvas.set(x, y, z, isPost ? "stripped_dark_oak_log[axis=y]" : y === DECK + 1 ? "acacia_planks" : "smooth_sandstone");
    }
    const isLanding = x === BROAD && [CLIMB.z, CLIMB.z - 1].includes(z);
    if (!isLanding) {
        canvas.set(x, ROOF + 1, z, "dark_oak_fence");
    }
}

function openFront(canvas) {
    canvas.set(FRONT, DECK + 1, 0, "spruce_door[facing=east,half=lower]");
    canvas.set(FRONT, DECK + 2, 0, "spruce_door[facing=east,half=upper]");
    canvas.set(FRONT, DECK + 3, 0, "spruce_planks");
    for (const z of [-2, 2]) {
        canvas.set(FRONT, DECK + 2, z, "glass_pane");
        canvas.set(FRONT - 1, DECK + 1, z, "spruce_trapdoor[facing=west,half=top]");
        canvas.set(FRONT - 1, DECK + 2, z, z < 0 ? "potted_oxeye_daisy" : "potted_allium");
        canvas.set(FRONT - 1, DECK + 3, z, "dark_oak_stairs[facing=east,half=top]");
    }
}

function openSides(canvas, lines) {
    for (let z = -2; z <= 2; z++) {
        if (z !== 0) {
            canvas.set(STERN, DECK + 2, z, "glass_pane");
        }
        canvas.set(STERN + 1, DECK + 1, z, "dark_oak_stairs[facing=west,half=top]");
        canvas.set(STERN + 1, DECK + 3, z, "dark_oak_slab");
    }
    for (const [side, out] of [[-1, "north"], [1, "south"]]) {
        const z = side * (lines.holds(WINDOW, DECK, 5) ? 5 : 4);
        canvas.set(WINDOW, DECK + 2, z, "glass_pane");
        canvas.set(WINDOW - 1, DECK + 2, z + side, `dark_oak_trapdoor[facing=${out},open=true]`);
        canvas.set(WINDOW + 1, DECK + 2, z + side, `dark_oak_trapdoor[facing=${out},open=true]`);
        canvas.set(WINDOW, DECK + 1, z + side, `dark_oak_trapdoor[facing=${out},half=top]`);
    }
}

function climbToRoof(canvas) {
    for (let step = 0; step < ROOF - DECK; step++) {
        const x = CLIMB.start + step;
        canvas.set(x, DECK + 1 + step, CLIMB.z, "spruce_stairs[facing=east]");
        if (step > 0) {
            canvas.fill([x, DECK + 1, CLIMB.z], [x, DECK + step, CLIMB.z], "spruce_planks");
        }
    }
    canvas.set(14, DECK + 1, -4, "barrel[facing=up]");
    canvas.set(15, DECK + 1, -4, "barrel[facing=north]");
    canvas.set(15, DECK + 2, -4, "barrel[facing=up]");
    canvas.set(16, DECK + 1, -4, "composter[level=0]");
}

/** A bunk to port, the chart table to starboard, lockers under the stern window. */
function furnishRoom(canvas) {
    canvas.set(20, DECK + 1, -3, "spruce_stairs[facing=east]");
    canvas.fill([18, DECK + 1, -3], [19, DECK + 1, -3], "light_blue_wool");
    canvas.set(19, DECK + 2, -3, "white_carpet");
    canvas.set(17, DECK + 1, -3, "spruce_trapdoor[facing=west,open=true]");
    canvas.set(18, DECK + 1, 3, "cartography_table");
    canvas.set(19, DECK + 1, 3, "spruce_slab[type=top]");
    canvas.set(19, DECK + 2, 3, "candle[candles=3,lit=true]");
    canvas.set(20, DECK + 1, 3, "barrel[facing=up]");
    canvas.set(19, DECK + 1, 2, "spruce_stairs[facing=north]");
    canvas.fill([21, DECK + 1, -1], [21, DECK + 1, 1], "spruce_slab[type=top]");
    canvas.set(21, DECK + 1, -2, "barrel[facing=west]");
    canvas.set(21, DECK + 1, 2, "bookshelf");
    canvas.set(21, DECK + 2, 1, "potted_fern");
    canvas.set(21, DECK + 2, -1, "potted_azure_bluet");
    canvas.set(15, DECK + 1, -2, "barrel[facing=up]");
    canvas.set(15, DECK + 2, -2, "lantern");
    canvas.set(15, DECK + 1, 2, "crafting_table");
    canvas.set(18, ROOF - 1, 0, "lantern[hanging=true]");
    canvas.fill([17, DECK + 1, -1], [19, DECK + 1, 1], (x, y, z) => (z === 0 ? "orange_carpet" : "brown_carpet"));
}

/** The wheel is an open board with four spokes on a post. The helmsman stands behind it and looks west. */
function furnishRoof(canvas) {
    canvas.set(17, ROOF + 1, 0, "stripped_dark_oak_log[axis=y]");
    canvas.set(17, ROOF + 2, 0, "dark_oak_fence");
    canvas.set(18, ROOF + 2, 0, "oak_trapdoor[facing=east,open=true]");
    for (const side of [-1, 1]) {
        canvas.set(STERN, ROOF + 2, side * 3, "lantern");
        canvas.set(FRONT, ROOF + 2, side * NARROW_HALF, "lantern");
    }
    canvas.fill([21, ROOF + 1, -1], [21, ROOF + 1, 1], "spruce_stairs[facing=east]");
}
