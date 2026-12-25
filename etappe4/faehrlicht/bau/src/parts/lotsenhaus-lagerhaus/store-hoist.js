import { fullBlock } from "../../kit/styles.js";
import { put } from "../gasthaus-garkueche/pieces.js";
import { STORE } from "./store-plan.js";

const { half, middle, upper, eaves, gate, hoist } = STORE;
const HOOD = 2;
const RIDGE = eaves + 8;
const LOAD = { x: 11, y: 6 };

/** The end above the square: gate, hatch, and under a hood the beam with pulley and load. */
export function buildHoist(frame, style) {
    extendRoof(frame, style);
    hangLoad(frame, style);
    for (const base of [0, upper]) {
        openLeaf(frame, base, style);
    }
    for (let z = gate.from; z <= gate.to; z++) {
        frame.set(half, 0, z, "stone_bricks");
        frame.set(half, upper + 1, z, `${style.wood}_fence_gate[facing=east]`);
    }
    buildWindlass(frame, style);
}

function extendRoof(frame, { wood, frame: post }) {
    const { reach } = hoist;
    for (let x = half + 1; x <= reach; x++) {
        const material = x === reach ? wood : "dark_oak";
        for (let across = -HOOD; across <= HOOD; across++) {
            const y = RIDGE - Math.abs(across);
            if (across === 0) {
                frame.set(x, y, middle, fullBlock(material));
                frame.set(x, y + 1, middle, `${wood}_slab`);
                frame.set(x, y - 1, middle, `${post}[axis=x]`);
            } else {
                const uphill = across > 0 ? "north" : "south";
                frame.set(x, y, middle + across, `${material}_stairs[facing=${uphill}]`);
                frame.set(x, y - 1, middle + across, `${wood}_stairs[facing=${across > 0 ? "south" : "north"},half=top]`);
            }
        }
    }
    frame.fill([-half + 11, hoist.y, middle], [reach, hoist.y, middle], `${post}[axis=x]`);
    frame.set(half + 1, hoist.y - 1, middle, `${wood}_stairs[facing=west,half=top]`);
    frame.set(reach, hoist.y + 1, middle, `${post}[axis=y]`);
}

/** A pallet with bales and a cask halfway between the ground and the hatch. */
function hangLoad(frame) {
    const { x, y } = LOAD;
    frame.set(x, hoist.y - 1, middle, "grindstone[face=ceiling,facing=north]");
    frame.fill([x, y + 2, middle], [x, hoist.y - 2, middle], "iron_chain[axis=y]");
    put(frame, [
        [x, y + 1, middle, "barrel[facing=up]"],
        [x, y, middle - 1, "white_wool"],
        [x, y, middle, "brown_wool"],
        [x, y, middle + 1, "barrel[facing=south]"],
        [x, y - 1, middle - 1, "spruce_slab[type=top]"],
        [x, y - 1, middle, "spruce_slab[type=top]"],
        [x, y - 1, middle + 1, "spruce_slab[type=top]"],
    ]);
}

/** Both leaves stand open against the wall. */
function openLeaf(frame, base, { wood }) {
    frame.fill([half, base + 1, gate.from], [half, base + 3, gate.to], "air");
    for (const [from, to] of [[gate.from - 2, gate.from - 1], [gate.to + 1, gate.to + 2]]) {
        for (let z = from; z <= to; z++) {
            for (let y = 1; y <= 3; y++) {
                const isBrace = y !== 2;
                frame.set(half + 1, base + y, z, `${isBrace ? wood : "spruce"}_trapdoor[facing=east,half=bottom,open=true]`);
            }
        }
    }
    for (const [z, facing] of [[gate.from, "north"], [gate.to, "south"]]) {
        frame.set(half, base + 3, z, `${wood}_stairs[facing=${facing},half=top]`);
    }
}

/** The drum in the loft from which the rope runs up to the beam. */
function buildWindlass(frame, { wood, frame: post }) {
    const x = 5;
    const y = upper + 1;
    for (const z of [middle - 2, middle + 2]) {
        frame.set(x, y, z, `${post}[axis=y]`);
        frame.set(x, y + 1, z, `${wood}_slab`);
    }
    frame.fill([x, y, middle - 1], [x, y, middle + 1], "stripped_oak_log[axis=z]");
    frame.fill([x, y + 1, middle], [x, hoist.y - 1, middle], "iron_chain[axis=y]");
}
