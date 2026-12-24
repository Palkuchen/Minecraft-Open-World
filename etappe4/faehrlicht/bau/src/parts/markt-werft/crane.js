import { CRANE } from "../../../../entwurf/src/plan.js";
import { hangLoad, stackCrates } from "./crane-goods.js";
import { DECK, FEET } from "./site.js";

const HALF = { x: 3, z: 2 };
const PLATFORM = 9;
const HUB = 4;
const WHEEL = 3;
const MAST = { x: 1, top: 17 };
const JIB = { from: 3, to: 12, rise: 10 };
const ROPE = MAST.top - 1;

/** A quay crane with a tread wheel. Local x grows towards the water, y counts from the quay. */
export function buildCrane(canvas) {
    const frame = canvas.facing("south", [CRANE.x, DECK, CRANE.z]);
    buildTower(frame);
    buildWheel(frame);
    buildPlatform(frame);
    raiseMast(frame);
    coverWinch(frame);
    layJib(frame);
    hangLoad(frame, { from: MAST.x + 1, drop: JIB.to + 1, rope: ROPE });
    stackCrates(frame);
    return [{ name: "Platz der Kranmeisterin", at: [-67, FEET, -16] }];
}

function buildTower(frame) {
    for (const x of [-HALF.x, HALF.x]) {
        for (const z of [-HALF.z, HALF.z]) {
            frame.set(x, 0, z, "polished_andesite");
            frame.set(x, 1, z, "stone_bricks");
            frame.fill([x, 2, z], [x, PLATFORM - 1, z], "dark_oak_log[axis=y]");
            const inward = x < 0 ? "west" : "east";
            frame.set(x - Math.sign(x), PLATFORM - 2, z, `dark_oak_stairs[facing=${inward},half=top]`);
        }
        frame.fill([x, PLATFORM - 1, 1 - HALF.z], [x, PLATFORM - 1, HALF.z - 1], "stripped_dark_oak_log[axis=z]");
    }
    for (const z of [-HALF.z, HALF.z]) {
        frame.fill([1 - HALF.x, PLATFORM - 1, z], [HALF.x - 1, PLATFORM - 1, z], "stripped_dark_oak_log[axis=x]");
        frame.fill([0, 1, z], [0, HUB, z], "stripped_dark_oak_log[axis=y]");
        frame.fill([1 - HALF.x, 1, z], [HALF.x - 1, 1, z], "dark_oak_fence");
    }
}

/** A drum between the frames: rim of boards, spokes on both faces and an axle on two posts. */
function buildWheel(frame) {
    for (let x = -WHEEL; x <= WHEEL; x++) {
        for (let up = -WHEEL; up <= WHEEL; up++) {
            const distance = Math.hypot(x, up);
            const y = HUB + 1 + up;
            if (distance > WHEEL - 0.8 && distance < WHEEL + 0.5) {
                frame.fill([x, y, -1], [x, y, 1], (px, py, z) => (z === 0 ? "spruce_planks" : "stripped_oak_wood"));
            }
        }
    }
    const hub = HUB + 1;
    for (const z of [-1, 1]) {
        frame.fill([1 - WHEEL, hub, z], [WHEEL - 1, hub, z], "spruce_fence");
        frame.fill([0, hub + 1 - WHEEL, z], [0, hub + WHEEL - 1, z], "spruce_fence");
    }
    frame.fill([0, hub, -HALF.z], [0, hub, HALF.z], "dark_oak_log[axis=z]");
}

/** The upper part rests on a round table and could turn. */
function buildPlatform(frame) {
    const [wide, deep] = [HALF.x + 1, HALF.z + 1];
    for (let x = -wide; x <= wide; x++) {
        for (let z = -deep; z <= deep; z++) {
            const isEdge = Math.abs(x) === wide || Math.abs(z) === deep;
            const isCorner = Math.abs(x) === wide && Math.abs(z) === deep;
            if (!isCorner) {
                frame.set(x, PLATFORM, z, isEdge ? `dark_oak_stairs[facing=${edgeFacing(x, z, wide)},half=top]` : "spruce_planks");
            }
            if (isEdge && !isCorner && x < HALF.x) {
                frame.set(x, PLATFORM + 1, z, "dark_oak_fence");
            }
        }
    }
    frame.fill([-wide, 1, 0], [-wide, PLATFORM, 0], "ladder[facing=west]");
    frame.fill([-HALF.x, 1, 0], [-HALF.x, PLATFORM - 1, 0], "stripped_dark_oak_log[axis=y]");
    frame.set(-wide, PLATFORM + 1, 0, "air");
}

function edgeFacing(x, z, wide) {
    if (Math.abs(x) === wide) {
        return x > 0 ? "west" : "east";
    }
    return z > 0 ? "north" : "south";
}

/** Two legs meet under the upper sheave. The winch stands behind them. */
function raiseMast(frame) {
    const { x, top } = MAST;
    for (const side of [-1, 1]) {
        frame.fill([x, PLATFORM + 1, side * 2], [x, PLATFORM + 3, side * 2], "stripped_dark_oak_log[axis=y]");
        frame.fill([x, PLATFORM + 4, side], [x, top - 1, side], "stripped_dark_oak_log[axis=y]");
        frame.set(x, PLATFORM + 4, side * 2, `dark_oak_stairs[facing=${side > 0 ? "north" : "south"}]`);
        frame.set(x, PLATFORM + 3, side, `dark_oak_stairs[facing=${side > 0 ? "south" : "north"},half=top]`);
    }
    frame.set(x, PLATFORM + 5, 0, "stripped_dark_oak_log[axis=z]");
    frame.fill([x, top, -1], [x, top, 1], "stripped_dark_oak_log[axis=z]");
    frame.set(x, top + 1, 0, "dark_oak_slab");
    frame.set(x, top - 1, 0, "spruce_planks");
    frame.fill([-2, PLATFORM + 1, -1], [-2, PLATFORM + 1, 1], "stripped_oak_log[axis=z]");
    for (const side of [-2, 2]) {
        frame.set(-2, PLATFORM + 1, side, "spruce_trapdoor[facing=south,open=true]");
    }
}

/** A small roof like the ones of the town, one boat's length long. */
function coverWinch(frame) {
    const eaves = PLATFORM + 4;
    for (const x of [-3, -1]) {
        for (const z of [-2, 2]) {
            frame.fill([x, PLATFORM + 1, z], [x, eaves - 1, z], "dark_oak_fence");
        }
    }
    for (let x = -4; x <= 0; x++) {
        const isStem = x === -4 || x === 0;
        const wood = isStem ? "dark_oak" : "spruce";
        for (const [side, facing] of [[-1, "south"], [1, "north"]]) {
            if (!isStem) {
                frame.set(x, eaves, side * 2, `${wood}_stairs[facing=${facing}]`);
            }
            frame.set(x, eaves + (isStem ? 0 : 1), side, `${wood}_stairs[facing=${facing}]`);
        }
        frame.set(x, eaves + 1, 0, `${wood}_planks`);
        frame.set(x, eaves + 2, 0, "stripped_oak_log[axis=x]");
    }
    frame.set(-4, eaves, 0, "dark_oak_planks");
    frame.set(-2, eaves, 0, "lantern[hanging=true]");
}

const jibAt = (x) => JIB.rise + Math.floor((x - JIB.from) / 2);

/** One long beam in half steps, held by a stay from the head of the mast. */
function layJib(frame) {
    for (let x = MAST.x; x <= JIB.to; x++) {
        const y = jibAt(Math.max(x, JIB.from));
        const isFirst = (x - JIB.from) % 2 === 0;
        frame.set(x, y, 0, "stripped_spruce_log[axis=x]");
        if (x > JIB.from) {
            frame.set(x, isFirst ? y - 1 : y + 1, 0, isFirst ? "spruce_slab[type=top]" : "spruce_slab");
        }
    }
    frame.fill([JIB.to, jibAt(JIB.to) + 1, 0], [JIB.to, ROPE - 1, 0], "stripped_dark_oak_log[axis=y]");
}
