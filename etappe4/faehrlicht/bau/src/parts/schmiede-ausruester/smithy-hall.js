import { BACK, CROSS_BEAM, EAVES, HALF, PARTITION, POST } from "./smithy-plan.js";

const TRUSS = EAVES + 1;
const PANEL = "spruce_planks";
const STEEL = "end_rod[facing=down]";
const SHAFT_WOOD = "waxed_exposed_lightning_rod";

export function furnishHall(frame) {
    setTrusses(frame);
    fillTrough(frame);
    placeTools(frame);
    hangWeapons(frame.facing("east", [PARTITION, 0, -5]));
}

/** Two trusses carry the lamps. */
function setTrusses(frame) {
    for (const x of [0, 6]) {
        frame.fill([x, TRUSS, BACK + 1], [x, TRUSS, -1], CROSS_BEAM);
        frame.fill([x, TRUSS + 1, BACK / 2], [x, EAVES + 5, BACK / 2], POST);
        for (const z of [-3, -8]) {
            frame.set(x, TRUSS - 1, z, "iron_chain");
            frame.set(x, TRUSS - 2, z, "lantern[hanging=true]");
        }
    }
}

/** The quenching trough is closed on every side. */
function fillTrough(frame) {
    frame.fill([HALF - 2, 1, -8], [HALF - 1, 1, -4], "polished_tuff");
    frame.fill([HALF - 1, 1, -7], [HALF - 1, 1, -5], "water[level=0]");
}

function placeTools(frame) {
    frame.set(3, 0, -6, "polished_deepslate");
    frame.set(3, 1, -6, "anvil[facing=east]");
    frame.set(0, 1, -5, "chipped_anvil[facing=south]");
    frame.set(HALF - 1, 1, -3, "smithing_table");
    frame.set(HALF - 1, 1, -2, "grindstone[face=floor,facing=west]");
    frame.set(HALF - 1, 1, -1, "barrel[facing=up]");
    frame.set(HALF - 1, 2, -1, "candle[candles=3,lit=true]");
    frame.set(HALF - 1, 2, -3, "lantern");
    frame.set(HALF - 1, 2, -8, "lantern");
    buildBellows(frame);
}

function buildBellows(frame) {
    frame.set(0, 1, -10, "spruce_slab[type=top]");
    frame.set(0, 2, -10, "brown_wool");
    frame.set(0, 3, -10, "spruce_trapdoor[facing=west,half=bottom]");
    frame.set(-1, 1, -11, "barrel[facing=south]");
    frame.set(0, 1, -11, "coal_block");
    frame.set(-1, 2, -11, "coal_block");
}

/** Blades, axes and a shield on a boarded wall. Everything is made of blocks, seen from the hall. */
function hangWeapons(wall) {
    wall.fill([-2, 2, 0], [1, 4, 0], PANEL);
    for (const x of [-2, 0]) {
        wall.set(x, 4, 1, `${SHAFT_WOOD}[facing=up]`);
        wall.set(x, 3, 1, STEEL);
    }
    wall.set(-1, 3, 1, "waxed_copper_trapdoor[facing=south,half=bottom,open=true]");
    wall.fill([2, 1, 1], [2, 3, 1], `${SHAFT_WOOD}[facing=up]`);
    for (const x of [1, 3]) {
        wall.set(x, 3, 1, "iron_trapdoor[facing=south,half=bottom,open=true]");
    }
}
