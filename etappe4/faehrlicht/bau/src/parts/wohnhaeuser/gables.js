import { fullBlock } from "../../kit/styles.js";
import { pick } from "../../kit/walls.js";

const CLIMB = 6;

const roofOf = ({ home, style }) => (home.roof === "hull" ? style.roof : style.tiles);
/** A hull bulges out over the wall, a gable roof starts right on it. */
const faceOf = ({ home }) => (home.roof === "hull" ? 1 : 0);

/** A small house front in the roof with a single window. */
export function buildDormer(h, { side = "front", x = 0 }) {
    const base = h.eaves + (h.home.roof === "hull" ? 2 : 1);
    buildGablet(h, h.sides[side].wall, { x, half: 2, base, window: 0 });
}

/** A wide gable that continues the front up into the roof. */
export function buildCrossGable(h, { side = "front", x = 0, half = 4 }) {
    buildGablet(h, h.sides[side].wall, { x, half, base: h.eaves, window: half > 3 ? 1 : 0 });
}

/**
 * Its ridge runs inwards until it meets the main roof. `half` is the distance to the outermost stair at height
 * `base`, `window` the half width of the glass.
 */
function buildGablet(h, wall, { x: middle, half, base, window }) {
    const { style, eaves, seed } = h;
    const roof = roofOf(h);
    const face = faceOf(h);
    for (let across = -half; across <= half; across++) {
        const x = middle + across;
        const y = base + half - Math.abs(across);
        const uphill = across < 0 ? "east" : "west";
        const downhill = across < 0 ? "west" : "east";
        for (let z = face + 1; z > face - CLIMB; z--) {
            if (z < face && !wall.isAir(x, y, z)) {
                break;
            }
            const isEdge = z > face;
            const wood = isEdge ? style.wood : roof;
            wall.set(x, y, z, across === 0 ? fullBlock(wood) : `${wood}_stairs[facing=${uphill}]`);
            if (across === 0) {
                wall.set(x, y + 1, z, `${style.wood}_slab`);
            }
            if (Math.abs(across) < half && z !== face) {
                wall.set(x, y - 1, z, isEdge ? (across === 0 ? `${style.frame}[axis=z]` : `${style.wood}_stairs[facing=${downhill},half=top]`) : fullBlock(style.wood));
            }
        }
        if (Math.abs(across) < half) {
            for (let up = eaves; up < y; up++) {
                wall.set(x, up, face, faceAt(style, { across, up: up - eaves, window, isCorner: Math.abs(across) === half - 1, seed }));
            }
        }
    }
    const top = Math.min(eaves + 2, base + half - window - 1);
    wall.fill([middle - window, eaves + 1, face], [middle + window, top, face], "glass_pane");
    if (h.open) {
        hollow(wall, { middle, window, from: face - 1, eaves, top });
    }
    wall.fill([middle - window, eaves, face + 1], [middle + window, eaves, face + 1], `${style.wood}_trapdoor[facing=south,half=top]`);
}

function faceAt(style, { across, up, window, isCorner, seed }) {
    if (up === 0) {
        return `${style.frame}[axis=x]`;
    }
    if (isCorner || (window > 0 && Math.abs(across) === window + 1) || (across === 0 && up > 2)) {
        return `${style.frame}[axis=y]`;
    }
    return pick(style.wall, across, up, seed);
}

/** Lets the light of the window fall into an open roof. */
function hollow(wall, { middle, window, from, eaves, top }) {
    for (let x = middle - window; x <= middle + window; x++) {
        for (let y = eaves + 1; y <= top; y++) {
            for (let z = from; z > from - 3; z--) {
                wall.set(x, y, z, "air");
            }
        }
    }
}

/** A long low dormer on a gable roof: its own roof is flatter than the main one. */
export function buildShedDormer(h, { side = "front", x: middle = 0, half = 3 }) {
    const { style, eaves, seed, open } = h;
    const { wall } = h.sides[side];
    const top = eaves + 4;
    const isPost = (x) => Math.abs(x - middle) === half || x === middle;
    for (let x = middle - half; x <= middle + half; x++) {
        for (let y = eaves + 1; y < top; y++) {
            const glass = y > eaves + 1 && !isPost(x);
            wall.set(x, y, 0, glass ? "glass_pane" : isPost(x) ? `${style.frame}[axis=y]` : pick(style.wall, x, y, seed));
            for (let z = -1; z > eaves - y - 1; z--) {
                const cheek = Math.abs(x - middle) === half;
                if (cheek && z > eaves - y + 1) {
                    wall.set(x, y, z, pick(style.wall, z, y, seed));
                } else if (open && !cheek) {
                    wall.set(x, y, z, "air");
                }
            }
        }
    }
    for (let x = middle - half - 1; x <= middle + half + 1; x++) {
        const isRim = Math.abs(x - middle) > half;
        const slab = isRim ? style.wood : style.tiles;
        [[1, "bottom"], [0, "bottom"], [-1, "double"], [-2, "double"]].forEach(([z, type]) => wall.set(x, top, z, `${slab}_slab[type=${type}]`));
        if (!isRim) {
            wall.set(x, top - 1, 1, `${style.wood}_trapdoor[facing=south,half=top]`);
        }
    }
}
