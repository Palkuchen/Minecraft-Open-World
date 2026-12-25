import { chance } from "../../../../entwurf/src/noise.js";
import { SIDES, STOREYS, band, cellsWhere, inward } from "./shape.js";
import { TRIM } from "./tower.js";

const { radius: FOOT } = STOREYS[0];
const BUTTRESS_HEIGHT = 4;
const RING = { from: 8.5, to: 11.5, edge: 12.6 };
const GATE_HALF = 2;
const STAIR_HALF = 3;
const PLANTS = ["fern", "short_grass", "oxeye_daisy", "short_grass", "azure_bluet", "fern", "cornflower"];
const atGate = (x, z, half = GATE_HALF) => x > 0 && Math.abs(z) <= half;

export function buildFoot(frame) {
    layRing(frame);
    buildSkirt(frame);
    Object.entries(SIDES).forEach(([side, [dx, dz]]) => [-3, 3].forEach((along) => buildButtress(frame.facing(side, [dx * 8, 0, dz * 8]), along)));
    buildGate(frame);
    buildBenches(frame);
}

/** A swept ring of stone with a kerb, open where the stair of the hill arrives. The beds between the buttresses are soil. */
function layRing(frame) {
    for (const [x, z] of band(FOOT, RING.edge)) {
        const distance = Math.hypot(x, z);
        const isAxis = atGate(x, z, STAIR_HALF);
        if (distance > RING.to && isAxis) {
            continue;
        }
        const isKerb = distance > RING.to;
        const spoke = Math.abs(x) === Math.abs(z) || x === 0 || z === 0;
        frame.set(x, 0, z, isKerb ? "stone_bricks" : spoke ? "polished_tuff" : chance(x, z, 71) < 0.25 ? "andesite" : "polished_andesite");
    }
}

function buildSkirt(frame) {
    for (const [x, z] of band(FOOT, FOOT + 1)) {
        if (!atGate(x, z)) {
            frame.set(x, 1, z, `stone_brick_stairs[facing=${inward(x, z)}]`);
        }
    }
    const isBed = (x, z) => Math.hypot(x, z) > FOOT + 1 && Math.hypot(x, z) <= FOOT + 2 && Math.min(Math.abs(x), Math.abs(z)) >= 4;
    for (const [x, z] of cellsWhere(isBed)) {
        frame.set(x, 0, z, "grass_block");
        frame.set(x, 1, z, chance(x, z, 72) < 0.35 ? "azalea_leaves" : PLANTS[Math.floor(chance(x, z, 73) * PLANTS.length)]);
    }
}

/** Seen from outside. Every side of the tower leans on two of them. */
function buildButtress(view, along) {
    view.fill([along, 1, 0], [along, BUTTRESS_HEIGHT, 0], "stone_bricks");
    view.fill([along, 1, -1], [along, BUTTRESS_HEIGHT, -1], "stone_bricks");
    view.set(along, BUTTRESS_HEIGHT + 1, 0, "stone_brick_stairs[facing=north]");
    view.set(along, 1, 1, "stone_brick_stairs[facing=north]");
}

/** An open porch towards the town, behind it a door between two small windows. */
function buildGate(frame) {
    const view = frame.facing("east", [8, 0, 0]);
    view.fill([-1, 1, -1], [1, 3, 1], "air");
    view.fill([-1, 0, -2], [1, 0, 1], "polished_tuff");
    for (const x of [-2, 2]) {
        view.fill([x, 1, -1], [x, 4, 0], TRIM);
        view.set(x, 1, 1, `${TRIM}_stairs[facing=north]`);
    }
    view.fill([-2, 4, -1], [2, 4, 0], TRIM);
    for (const [x, facing] of [[-1, "west"], [1, "east"]]) {
        view.fill([x, 3, -1], [x, 3, 0], `${TRIM}_stairs[facing=${facing},half=top]`);
    }
    for (let x = -2; x <= 2; x++) {
        view.set(x, 5, 0, "waxed_oxidized_cut_copper_stairs[facing=north]");
        view.set(x, 4, 1, "waxed_oxidized_cut_copper_slab[type=top]");
    }
    view.set(0, 4, 1, "waxed_oxidized_cut_copper");
    view.set(0, 3, 1, "lantern[hanging=true]");
    view.fill([-1, 1, -2], [1, 3, -2], "stripped_spruce_log[axis=y]");
    for (const x of [-1, 1]) {
        view.set(x, 2, -2, "glass_pane");
    }
    view.set(0, 1, -2, "spruce_door[facing=north,half=lower]");
    view.set(0, 2, -2, "spruce_door[facing=north,half=upper]");
    view.fill([-1, 1, -3], [1, 3, -3], "air");
}

/** Both benches look at the open sea in the west. */
function buildBenches(frame) {
    for (const z of [-5, 5]) {
        const view = frame.facing("west", [-10, 0, z]);
        for (const x of [-1, 0, 1]) {
            view.set(x, 1, 0, "spruce_stairs[facing=north]");
        }
        view.set(-2, 1, 0, "spruce_trapdoor[facing=west,open=true]");
        view.set(2, 1, 0, "spruce_trapdoor[facing=east,open=true]");
    }
    for (const [x, z] of [[-7, 9], [-7, -9], [9, 7], [9, -7]]) {
        frame.set(x, 1, z, "stone_brick_wall");
        frame.set(x, 2, z, "spruce_fence");
        frame.set(x, 3, z, "lantern");
    }
}
