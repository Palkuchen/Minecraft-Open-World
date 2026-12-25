import { inlandAt } from "../../../../../entwurf/src/coast.js";
import { chance } from "../../../../../entwurf/src/noise.js";
import { BOUNDS, SEA_LEVEL } from "../../../../../entwurf/src/plan.js";
import { dice, pickAt } from "../random.js";

const SEED = 840;
const GAP = 6;
const CORALS = ["dead_tube_coral_fan", "dead_brain_coral_fan", "dead_horn_coral_fan", "dead_bubble_coral_fan"];
const SHELL_SHARE = 0.035;
const DRIFTWOOD = ["stripped_pale_oak_wood", "stripped_pale_oak_wood", "stripped_spruce_wood"];

const FINDS = [driftLog, driftLog, driftLog, forkedLog, crateWreck, hullRibs, lostFloats];

/** What the sea leaves on the beaches: bleached logs, crates, ribs of old boats and dead corals. */
export function strewShore(site) {
    const placed = [];
    for (let x = BOUNDS.west + 45; x < BOUNDS.east; x++) {
        for (let z = BOUNDS.north; z <= BOUNDS.south; z++) {
            const ground = site.ground(x, z);
            if (ground < SEA_LEVEL || ground > SEA_LEVEL + 2 || inlandAt(x, z) > 14 || site.level(x, z) >= 0 || !site.isOpen(x, z)) {
                continue;
            }
            const isFar = placed.every(([otherX, otherZ]) => Math.hypot(otherX - x, otherZ - z) > GAP);
            if (isFar && chance(x, z, SEED) < 0.5) {
                const roll = dice(x, z, SEED + 1);
                const find = roll.pick(FINDS);
                if (["south", "east", "north", "west"].some((facing) => leave(site, find, roll, facing, [x, ground, z]))) {
                    placed.push([x, z]);
                }
            } else if (site.nameAt(x, ground, z) === "sand" && chance(x, z, SEED + 2) < SHELL_SHARE) {
                site.canvas.set(x, ground + 1, z, `${pickAt(CORALS, x, z, SEED + 3)}[waterlogged=false]`);
                site.claim(x, z);
            }
        }
    }
}

function leave(site, find, roll, facing, [x, ground, z]) {
    const draft = site.draft();
    find(draft.facing(facing, [x, ground, z]), roll);
    const lies = draft.columns().every(([cellX, cellZ]) => site.ground(cellX, cellZ) === ground);
    return lies && site.build(draft);
}

function driftLog(frame, { pick, between }) {
    const length = Math.floor(between(2, 5));
    frame.fill([0, 1, 0], [length - 1, 1, 0], `${pick(DRIFTWOOD)}[axis=x]`);
}

function forkedLog(frame) {
    frame.fill([0, 1, 0], [3, 1, 0], "stripped_pale_oak_wood[axis=x]");
    frame.set(2, 1, 1, "stripped_pale_oak_wood[axis=z]");
    frame.set(3, 2, 0, "pale_oak_fence");
    frame.set(-1, 1, 0, "pale_oak_stairs[facing=east]");
}

function crateWreck(frame) {
    frame.set(0, 1, 0, "barrel[facing=east]");
    frame.set(1, 1, 1, "barrel[facing=up]");
    frame.set(1, 1, 0, "spruce_trapdoor[facing=south,half=bottom,open=false]");
    frame.set(-1, 1, 0, "spruce_slab");
}

function hullRibs(frame) {
    frame.fill([-2, 1, 0], [2, 1, 0], "stripped_dark_oak_wood[axis=x]");
    for (const x of [-2, 0, 2]) {
        for (const side of [-1, 1]) {
            frame.set(x, 1, side, `dark_oak_stairs[facing=${side > 0 ? "south" : "north"}]`);
            frame.set(x, 2, side, "dark_oak_fence");
        }
    }
}

function lostFloats(frame) {
    frame.set(0, 1, 0, "spruce_fence");
    frame.set(1, 1, 0, "orange_wool_slab");
    frame.set(-1, 1, 0, "white_wool_slab");
    frame.set(0, 1, 1, "brown_carpet");
}
