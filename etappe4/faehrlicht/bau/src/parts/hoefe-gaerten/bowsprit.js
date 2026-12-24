import { AREAS, LEVELS, SECRETS } from "../../../../entwurf/src/plan.js";
import { layPlanks, shipLines } from "../hafen/ship-hull.js";
import { carveGull } from "./gull.js";
import { buildSwing } from "./swing.js";

const PLAN = AREAS.find((area) => area.id === "bugspriet");
const GROUND = LEVELS[3].ground;
/** One block beside the plan: free of the wall in the south and of the garden of a house in the north. */
const MIDDLE = PLAN.z - 1;
const STERN = PLAN.x - 1;
const TIP = -80;
const FORE = GROUND + 1;
const STEP_X = -89;
const RAIL_FROM = -94;
const HALF = 4;
const LOOSE = /^air$|_leaves$|moss|grass|dirt/;
/** Courses from the keel to the raised deck. `x` runs against the world, because these ships look west. */
const LINES = shipLines({
    middle: 91,
    bow: -TIP,
    stern: -STERN,
    courses: {
        [GROUND - 4]: { half: 1.5, rake: 6 },
        [GROUND - 3]: { half: 2.6, rake: 4 },
        [GROUND - 2]: { half: 3.5, rake: 3 },
        [GROUND - 1]: { half: 4, rake: 1 },
        [GROUND]: { half: 4.2, rake: 0 },
        [FORE]: { half: 4.2, rake: 0 },
    },
});
const WOODS = { [GROUND - 1]: "dark_oak", [FORE]: "dark_oak" };
const holds = (x, y, z) => LINES.holds(-x, y, MIDDLE - z);
const isEdge = (x, y, z) => LINES.isEdge(-x, y, MIDDLE - z);

export function buildBowsprit(canvas) {
    const ship = canvas.facing("north", [0, 0, MIDDLE]);
    canvas.fill([STERN, GROUND + 1, MIDDLE - HALF], [TIP, GROUND + 5, MIDDLE + HALF], "air");
    layPlanks(ship, LINES, { bottom: GROUND - 4, deck: GROUND, wood: (y) => WOODS[y] ?? "spruce" });
    layDecks(canvas);
    buildRail(canvas);
    buildMast(canvas);
    buildSpar(canvas);
    buildBraces(canvas);
    furnishDeck(canvas);
    carveGull(canvas, [TIP + 1, GROUND - 1, MIDDLE]);
    const swing = buildSwing(canvas, { x: -84, z: MIDDLE, ground: LEVELS[2].ground, isHull: holds });
    return [
        { name: "bowsprit, way in", at: [STERN - 1, GROUND + 1, MIDDLE] },
        { name: "bowsprit, tip of the deck", at: [TIP - 3, FORE + 1, MIDDLE] },
        { name: "bowsprit, middle of the deck", at: [-86, FORE + 1, MIDDLE + 2] },
        ...swing,
        { name: "bowsprit, find 8", at: [SECRETS.find(({ id }) => id === 8).x + 6, LEVELS[2].ground + 1, 118] },
    ];
}

function layDecks(canvas) {
    for (let x = STERN; x <= TIP; x++) {
        for (let z = MIDDLE - HALF; z <= MIDDLE + HALF; z++) {
            if (!holds(x, GROUND, z)) {
                continue;
            }
            const seam = (z - MIDDLE) % 2 === 0 ? "spruce_planks" : "stripped_spruce_log[axis=x]";
            const edge = isEdge(x, GROUND, z);
            canvas.set(x, GROUND, z, edge ? "waxed_cut_copper" : seam);
            if (x > STEP_X) {
                canvas.set(x, FORE, z, isEdge(x, FORE, z) ? "dark_oak_planks" : seam);
            } else if (x === STEP_X) {
                canvas.set(x, FORE, z, "dark_oak_stairs[facing=east]");
            }
        }
    }
}

/** A fence with a broad hand rail. One can look over it, but not fall. */
function buildRail(canvas) {
    for (let x = RAIL_FROM; x <= TIP; x++) {
        for (let z = MIDDLE - HALF; z <= MIDDLE + HALF; z++) {
            const deck = x >= STEP_X ? FORE : GROUND;
            if (isEdge(x, GROUND, z)) {
                canvas.set(x, FORE, z, x > STEP_X ? "dark_oak_planks" : "dark_oak_fence");
                canvas.set(x, deck + 1, z, "dark_oak_fence");
                canvas.set(x, deck + 2, z, "spruce_slab");
            }
        }
    }
    for (const side of [-1, 1]) {
        const z = MIDDLE + side * HALF;
        canvas.fill([RAIL_FROM - 1, GROUND + 1, z], [RAIL_FROM - 1, GROUND + 3, z], "stripped_dark_oak_log[axis=y]");
        canvas.set(RAIL_FROM - 1, GROUND + 4, z, "lantern");
        canvas.fill([STEP_X, GROUND + 1, z], [STEP_X, FORE + 2, z], "stripped_dark_oak_log[axis=y]");
        canvas.set(STEP_X, FORE + 3, z, "lantern");
    }
}

/** A short mast with a furled sail marks the ship above the wall. */
function buildMast(canvas) {
    const x = -91;
    const yard = GROUND + 10;
    canvas.fill([x, GROUND + 1, MIDDLE], [x, yard + 2, MIDDLE], "stripped_spruce_log[axis=y]");
    canvas.fill([x, yard, MIDDLE - HALF], [x, yard, MIDDLE + HALF], "stripped_spruce_log[axis=z]");
    canvas.set(x, yard + 3, MIDDLE, "dark_oak_fence");
    canvas.set(x, GROUND + 5, MIDDLE, "waxed_cut_copper");
    for (let dz = -HALF + 1; dz < HALF; dz++) {
        canvas.set(x + 1, yard, MIDDLE + dz, dz === 0 ? "light_gray_wool" : "white_wool");
        canvas.set(x + 1, yard - 1, MIDDLE + dz, dz % 2 === 0 ? "birch_slab[type=top]" : "white_wool");
    }
    for (const side of [-1, 1]) {
        canvas.set(x, yard - 1, MIDDLE + side * HALF, "iron_chain[axis=y]");
        canvas.set(x, yard - 2, MIDDLE + side * HALF, "lantern[hanging=true]");
        canvas.set(x, GROUND + 1, MIDDLE + side, `dark_oak_stairs[facing=${side > 0 ? "north" : "south"}]`);
    }
}

/** The spar climbs from the deck over the tip of the ship. */
function buildSpar(canvas) {
    const spar = "stripped_spruce_log[axis=x]";
    canvas.set(TIP - 1, FORE + 1, MIDDLE, "dark_oak_planks");
    canvas.fill([TIP - 1, FORE + 2, MIDDLE], [TIP + 1, FORE + 2, MIDDLE], spar);
    canvas.set(TIP + 2, FORE + 2, MIDDLE, "spruce_stairs[facing=east]");
    canvas.fill([TIP + 2, FORE + 3, MIDDLE], [TIP + 4, FORE + 3, MIDDLE], spar);
    canvas.set(TIP + 5, FORE + 3, MIDDLE, "waxed_cut_copper");
    canvas.set(TIP + 5, FORE + 2, MIDDLE, "lantern[hanging=true]");
}

/** Beams climb from stone heads in the wall to the sides of the hull. */
function buildBraces(canvas) {
    const base = GROUND - 7;
    for (const dz of [-2, 2]) {
        const z = MIDDLE + dz;
        let x = TIP;
        while (LOOSE.test(canvas.get(x, base, z).name)) {
            x--;
        }
        canvas.fill([x - 1, base - 1, z], [x + 1, base, z], "polished_tuff");
        canvas.set(x + 1, base - 1, z, "polished_tuff_stairs[facing=west,half=top]");
        for (let step = 0; step < 8 && !holds(x + 1 + step, base + 1 + step, z); step++) {
            canvas.set(x + 1 + step, base + 1 + step, z, "stripped_dark_oak_log[axis=y]");
            canvas.set(x + 2 + step, base + 1 + step, z, "dark_oak_stairs[facing=west,half=top]");
        }
    }
}

function furnishDeck(canvas) {
    for (const side of [-1, 1]) {
        const z = MIDDLE + side * (HALF - 1);
        const facing = side > 0 ? "south" : "north";
        canvas.fill([-88, FORE + 1, z], [-86, FORE + 1, z], `spruce_stairs[facing=${facing}]`);
    }
    canvas.set(-90, GROUND + 1, MIDDLE - 3, "barrel[facing=up]");
    canvas.set(-90, GROUND + 1, MIDDLE + 3, "barrel[facing=up]");
    canvas.set(-90, GROUND + 2, MIDDLE + 3, "potted_oxeye_daisy");
}
