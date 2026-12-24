import { chance } from "../../../../../entwurf/src/noise.js";

const GRAIN = 131;
const LAYER = 53;
const FINE = 0.25;
const RAGGED = 0.26;
const FLAT_UNDERSIDE = 0.55;

/** Draws wood along a line. Every step joins the last one with a whole face. */
export function growLimb(draft, wood, points, [thickStart, thickEnd]) {
    let last = nearestWood(draft, points[0].map(Math.round));
    const lengths = points.slice(1).map((point, index) => Math.hypot(...point.map((part, axis) => part - points[index][axis])));
    const total = lengths.reduce((sum, length) => sum + length, 0);
    let done = 0;
    points.slice(1).forEach((to, index) => {
        const from = points[index];
        const direction = to.map((part, axis) => Math.abs(part - from[axis]));
        const axis = "xyz"[direction.indexOf(Math.max(...direction))];
        const state = `${wood}[axis=${axis}]`;
        const steps = Math.max(1, Math.ceil(lengths[index] / FINE));
        for (let step = 0; step <= steps; step++) {
            const next = from.map((start, part) => Math.round(start + ((to[part] - start) * step) / steps));
            const part = (done + (lengths[index] * step) / steps) / total;
            for (const [x, z] of [[next[0], last[2]], [next[0], next[2]]]) {
                draft.set(x, last[1], z, state);
            }
            thicken(draft, next, thickStart + (thickEnd - thickStart) * part, state);
            last = next;
        }
        done += lengths[index];
    });
    return last;
}

/** A limb starts at the trunk, even where rounding has moved it aside. */
function nearestWood(draft, place) {
    let best = { cell: place, distance: Infinity };
    for (const [key, cell] of draft.cells) {
        const distance = Math.hypot(...place.map((part, axis) => part - cell[axis]));
        if (!draft.loose.has(key) && distance < best.distance) {
            best = { cell: cell.slice(0, 3), distance };
        }
    }
    return best.cell;
}

function thicken(draft, [x, y, z], radius, state) {
    const reach = Math.floor(radius);
    for (let dx = -reach; dx <= reach; dx++) {
        for (let dz = -reach; dz <= reach; dz++) {
            if (Math.hypot(dx, dz) <= radius) {
                draft.set(x + dx, y, z + dz, state);
            }
        }
    }
}

/** A cloud of leaves with a ragged edge, small holes and a flat underside. */
export function growCloud(draft, [x, y, z], { wide, deep = wide, high, leaf, seed }) {
    const [reachX, reachY, reachZ] = [wide, high, deep].map(Math.ceil);
    for (let dy = -reachY; dy <= reachY; dy++) {
        for (let dx = -reachX; dx <= reachX; dx++) {
            for (let dz = -reachZ; dz <= reachZ; dz++) {
                const distance = Math.hypot(dx / wide, dy / high, dz / deep);
                const luck = chance(x + dx + (y + dy) * GRAIN, z + dz, seed);
                const isRagged = distance > 0.72 && luck < RAGGED + (dy < 0 ? 0.2 : 0);
                if (distance <= 1.02 && !isRagged && dy >= -high * FLAT_UNDERSIDE - 0.5) {
                    draft.leaf(x + dx, y + dy, z + dz, leaf(x + dx, y + dy, z + dz, dy / high, distance));
                }
            }
        }
    }
}

/** Two or three kinds of leaves in small patches: the first is the main one. */
export function mixLeaves([main, second, accent = second], seed, { second: share = 0.2, accent: rare = 0.06 } = {}) {
    return (x, y, z, height) => {
        const patch = chance(Math.floor(x / 2) + Math.floor(y / 2) * LAYER, Math.floor(z / 2), seed);
        if (patch < rare) {
            return accent;
        }
        return patch < share + (height < 0 ? share : 0) ? second : main;
    };
}

const ROOTS = [[1, 0, "west"], [-1, 0, "east"], [0, 1, "north"], [0, -1, "south"]];

/** The foot of the trunk spreads and reaches into the ground on a slope. */
export function growRoots(draft, { x, ground, z }, { wood, stairs, thick = 0, share = 0.7, seed }) {
    const { site } = draft;
    const out = Math.floor(thick) + 1;
    for (const [dx, dz, facing] of ROOTS) {
        for (let step = 1; step < out; step++) {
            for (let y = site.ground(x + dx * step, z + dz * step) + 1; y <= ground; y++) {
                draft.set(x + dx * step, y, z + dz * step, `${wood}[axis=y]`);
            }
        }
        const [footX, footZ] = [x + dx * out, z + dz * out];
        const foot = site.ground(footX, footZ);
        if (stairs && foot <= ground && foot >= ground - 1 && chance(footX, footZ, seed) < share) {
            draft.set(footX, foot + 1, footZ, `${stairs}[facing=${facing}]`);
        }
    }
}

export const along = (from, angle, length, rise) => [from[0] + Math.cos(angle) * length, from[1] + rise, from[2] + Math.sin(angle) * length];
