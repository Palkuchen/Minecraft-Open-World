import { chance } from "../../../../entwurf/src/noise.js";

const WOOD = "spruce_wood[axis=y]";
const LEAF = "birch_leaves";
const SEED = 67;
const LOBE = 1.3;
const CROWN = { radius: 6.2, top: 13, fall: 4.5 };
/** Limbs from the foot to the crown: start, end, thickness. The trunk leans over the water. */
const LIMBS = [
    { from: [0, 0, 0], to: [0, 4, 0], thick: 1.3 },
    { from: [0, 4, 0], to: [1, 7, 0], thick: 1 },
    { from: [1, 7, 0], to: [1, 10, 0], thick: 0.6 },
    { from: [1, 6, 0], to: [4, 9, 1], thick: 0.6 },
    { from: [0, 5, 0], to: [-3, 9, 2], thick: 0.6 },
    { from: [0, 7, 0], to: [-2, 9, -3], thick: 0.6 },
    { from: [1, 7, 0], to: [2, 9, -4], thick: 0.6 },
    { from: [1, 7, 0], to: [1, 9, 4], thick: 0.6 },
];
const ROOTS = [[2, 0, "west"], [-2, 0, "east"], [0, 2, "north"], [0, -2, "south"], [2, 1, "west"], [-1, 2, "north"]];
const LANTERNS = [[3, 2, 2], [2, -3, 3], [-2, 3, 2], [4, 0, 1], [-3, -1, 2]];
/** Gaps in the curtain through which one can walk and look. */
const OPENINGS = [{ dx: 0.75, dz: 0.66 }, { dx: 0.1, dz: 1 }, { dx: 0.5, dz: -0.87 }];

/** A large old willow, made of leaves only: a shallow dome whose edge hangs down in strands. */
export function growWillow(canvas, [x, ground, z]) {
    const at = ([dx, dy, dz]) => [x + dx, ground + dy, z + dz];
    growCrown(canvas, x, ground, z);
    LIMBS.forEach(({ from, to, thick }) => growLimb(canvas, at(from), at(to), thick));
    ROOTS.forEach(([dx, dz, facing]) => canvas.set(x + dx, ground + 1, z + dz, `spruce_stairs[facing=${facing}]`));
    LANTERNS.forEach(([dx, dz, length]) => hangLantern(canvas, x + dx, ground + 9, z + dz, length));
}

function growLimb(canvas, from, to, thick) {
    const steps = Math.max(...from.map((start, axis) => Math.abs(to[axis] - start))) * 2;
    let place = from;
    for (let step = 0; step <= steps; step++) {
        const next = from.map((start, axis) => Math.round(start + ((to[axis] - start) * step) / steps));
        canvas.set(next[0], place[1], place[2], WOOD);
        canvas.set(next[0], next[1], place[2], WOOD);
        place = next;
        const [px, py, pz] = next;
        const reach = Math.floor(thick);
        for (let dx = -reach; dx <= reach; dx++) {
            for (let dz = -reach; dz <= reach; dz++) {
                if (Math.hypot(dx, dz) <= thick) {
                    canvas.set(px + dx, py, pz + dz, WOOD);
                }
            }
        }
    }
}

function growCrown(canvas, x, ground, z) {
    const reach = Math.ceil(CROWN.radius);
    for (let dx = -reach; dx <= reach; dx++) {
        for (let dz = -reach; dz <= reach; dz++) {
            const turn = Math.atan2(dz, dx);
            const out = Math.hypot(dx, dz) / (CROWN.radius * (0.93 + 0.09 * Math.sin(3 * turn + 1)));
            if (out <= 1 && canvas.allows(x + dx, ground + 1, z + dz)) {
                const top = ground + Math.round(CROWN.top - CROWN.fall * out ** 2 + LOBE * out * Math.sin(5 * turn) + (chance(dx, dz, SEED) - 0.5));
                const bottom = top - 1 - strandLength(dx, dz, out);
                canvas.fill([x + dx, Math.max(bottom, ground + 1), z + dz], [x + dx, top, z + dz], LEAF);
            }
        }
    }
}

/** Strands are longest at the edge. Neighbours differ, so that light falls between them. */
function strandLength(dx, dz, out) {
    const away = Math.hypot(dx, dz) || 1;
    const isOpen = OPENINGS.some((opening) => (dx * opening.dx + dz * opening.dz) / away > 0.93);
    const luck = chance(dx, dz, SEED + 1);
    if (out < 0.62) {
        return luck < 0.3 ? 1 + Math.round(luck * 6) : 0;
    }
    const isStrand = (dx + dz) % 2 === 0 ? luck < 0.8 : luck < 0.3;
    if (!isStrand) {
        return 1;
    }
    return Math.round(isOpen ? 1 + luck * 3 : 4 + luck * 6);
}

function hangLantern(canvas, x, top, z, length) {
    let y = top;
    while (!canvas.get(x, y + 1, z).name.endsWith("leaves") && !canvas.get(x, y + 1, z).name.endsWith("wood")) {
        y++;
    }
    canvas.fill([x, y - length + 1, z], [x, y, z], "iron_chain[axis=y]");
    canvas.set(x, y - length, z, "lantern[hanging=true]");
}
