import { buildNiche, buildPassage } from "./gate-surroundings.js";
import { GATE_BACK as BACK, GATE_PIER as PIER, GATE_X, GROUND, inward, outward } from "./site.js";

const PODIUM = GROUND + 1;
const FOOT = PODIUM + 1;
const FRONT = GATE_X + 1;
const PODIUM_EAST = -143;
const PODIUM_HALF = 6;
/** Outer and inner edge of a rib for every course above the podium. */
const RIB = [[6, 5], [6, 5], [6, 5], [6, 5], [6, 5], [6, 4], [5, 4], [5, 3], [4, 2], [3, 1], [2, 0]];
const BANDS = [2, 5];
const GLOW_CENTER = 2.5;
const GLOW = [
    { reach: 1.85, depth: 2, face: "ochre_froglight", light: "ochre_froglight" },
    { reach: 3.4, depth: 1, face: "yellow_stained_glass", light: "ochre_froglight" },
    { reach: Infinity, depth: 0, face: "orange_stained_glass", light: "shroomlight" },
];
const KEEL = FOOT + RIB.length;

export function buildLandGate(canvas) {
    layPodium(canvas);
    buildPassage(canvas);
    for (const side of [-1, 1]) {
        buildNiche(canvas, side);
        bendFrontRib(canvas, side);
        bendRib(canvas, GATE_X, side);
    }
    planBack(canvas);
    lightGate(canvas);
    layKeel(canvas);
    return [
        { name: "podium before the gate", at: [PODIUM_EAST, FOOT, 0] },
        { name: "gate niche north", at: [BACK, GROUND + 1, -9] },
        { name: "gate niche south", at: [BACK, GROUND + 1, 9] },
    ];
}

function layPodium(canvas) {
    canvas.fill([BACK, PODIUM, -PODIUM_HALF], [PODIUM_EAST, PODIUM, PODIUM_HALF], (x, y, z) => (x === PODIUM_EAST || Math.abs(z) === PODIUM_HALF ? "polished_tuff" : "tuff_bricks"));
    for (let z = -PODIUM_HALF - 1; z <= PODIUM_HALF + 1; z++) {
        canvas.set(PODIUM_EAST + 1, PODIUM, z, "polished_tuff_stairs[facing=west]");
    }
    for (const side of [-1, 1]) {
        for (let x = GATE_X - 1; x <= PODIUM_EAST; x++) {
            canvas.set(x, PODIUM, side * PIER, `polished_tuff_stairs[facing=${inward(side)}]`);
        }
    }
    for (let z = -4; z <= 4; z += 2) {
        canvas.fill([FRONT + 1, PODIUM, z], [PODIUM_EAST - 1, PODIUM, z], "mud_bricks");
    }
}

const outerAt = (course) => RIB[course]?.[0] ?? 0;
const innerAt = (course) => RIB[course]?.[1] ?? 0;

/** The slender rib in front stands free of the wider one behind it. Copper bands hold its planks. */
function bendFrontRib(canvas, side) {
    RIB.forEach(([outer, inner], course) => {
        const y = FOOT + course;
        for (let z = Math.min(inner + 1, outer); z <= outer; z++) {
            canvas.set(FRONT, y, side * z, BANDS.includes(course) ? "stripped_oak_log[axis=y]" : "dark_oak_wood[axis=y]");
        }
        if (outerAt(course - 1) > outer) {
            canvas.set(FRONT, y, side * (outer + 1), `dark_oak_stairs[facing=${inward(side)}]`);
        }
        if (innerAt(course + 1) < inner) {
            canvas.set(FRONT, y, side * inner, `dark_oak_stairs[facing=${outward(side)},half=top]`);
        }
    });
    canvas.set(FRONT, FOOT, side * PODIUM_HALF, "chiseled_tuff_bricks");
    canvas.set(FRONT + 1, FOOT, side * PODIUM_HALF, "dark_oak_stairs[facing=west]");
}

function bendRib(canvas, x, side) {
    RIB.forEach(([outer, inner], course) => {
        const y = FOOT + course;
        for (let z = inner; z <= outer; z++) {
            canvas.set(x, y, side * z, z === inner ? "stripped_spruce_log[axis=y]" : "spruce_planks");
        }
        if (outerAt(course - 1) > outer) {
            canvas.set(x, y, side * (outer + 1), `spruce_stairs[facing=${inward(side)}]`);
        }
        if (inner > 0 && innerAt(course + 1) < inner) {
            canvas.set(x, y, side * (inner - 1), `spruce_stairs[facing=${outward(side)},half=top]`);
        }
    });
}

/** Three depths of glass, the brightest light sits deepest and shines through to the passage. */
function lightGate(canvas) {
    RIB.forEach(([outer, inner], course) => {
        const y = FOOT + course;
        for (let z = -outer; z <= outer; z++) {
            if (Math.abs(z) >= inner) {
                canvas.set(GATE_X - 1, y, z, "dark_oak_wood");
                canvas.set(GATE_X - 2, y, z, "dark_oak_planks");
                continue;
            }
            const { depth, face, light } = glowAt(Math.hypot(z, (course - GLOW_CENTER) * 0.75));
            canvas.set(GATE_X - depth, y, z, face);
            canvas.fill([GATE_X - depth - 1, y, z], [Math.min(BACK + 1, GATE_X - depth - 1), y, z], light);
        }
    });
}

function glowAt(distance) {
    return GLOW.find(({ reach }) => distance < reach);
}

/** The back is planked like a hull, with two ribs. */
function planBack(canvas) {
    RIB.forEach(([outer], course) => {
        const y = FOOT + course;
        for (let z = -outer; z <= outer; z++) {
            const isFrame = Math.abs(z) === 3 || Math.abs(z) === outer;
            canvas.set(BACK, y, z, isFrame ? "stripped_dark_oak_log[axis=y]" : course % 3 === 1 ? "dark_oak_planks" : "spruce_planks");
        }
        if (outerAt(course - 1) > outer) {
            for (const side of [-1, 1]) {
                for (const x of [BACK, BACK + 1, BACK + 2]) {
                    canvas.set(x, y, side * (outer + 1), `dark_oak_stairs[facing=${inward(side)}]`);
                }
            }
        }
    });
}

/** The keel holds both ribs together and reaches out over the podium. */
function layKeel(canvas) {
    canvas.fill([BACK, KEEL, 0], [FRONT + 1, KEEL, 0], "stripped_oak_log[axis=x]");
    for (const side of [-1, 1]) {
        for (let x = BACK; x <= FRONT; x++) {
            canvas.set(x, KEEL, side, `dark_oak_stairs[facing=${inward(side)}]`);
        }
    }
    canvas.set(FRONT + 1, KEEL - 1, 0, "stripped_oak_log[axis=y]");
    canvas.set(FRONT + 1, KEEL - 2, 0, "oak_stairs[facing=west,half=top]");
    canvas.set(FRONT + 2, KEEL, 0, "oak_stairs[facing=west,half=top]");
}
