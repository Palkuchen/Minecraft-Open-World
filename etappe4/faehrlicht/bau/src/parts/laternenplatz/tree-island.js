import { chance } from "../../../../entwurf/src/noise.js";
import { GROUND } from "./site.js";

const RIM = 3.6;
const BED = 2.6;
const PLANTS = ["fern", "leaf_litter[segment_amount=3]", "orange_tulip", "short_grass", "leaf_litter[segment_amount=2]", "oxeye_daisy", "leaf_litter[segment_amount=4]"];
const SEED = 41;
const TRUNK = [[-1, 2, 0], [-1, 3, 0], [0, 2, -1], [0, 5, 0], [0, 6, 0], [0, 2, 0], [0, 3, 0], [0, 4, 0], [1, 4, 0], [1, 5, 0], [1, 6, 0], [1, 7, 0], [0, 7, 0], [0, 8, 0], [0, 9, 0]];
const BRANCHES = [[2, 6, 0], [3, 7, 0], [0, 6, 1], [0, 6, 2], [0, 7, 3], [-1, 7, 0], [-2, 7, -1], [-2, 8, -1], [1, 7, -1], [1, 7, -2]];
const ROOTS = [[1, 0, "west"], [-1, 0, "east"], [0, 1, "north"], [0, -1, "south"]];
/** Middle and radii of every cloud of leaves. */
const CLOUDS = [
    { at: [0, 10, 0], wide: 2.7, high: 1.7 },
    { at: [3, 8, 0], wide: 2.3, high: 1.4 },
    { at: [0, 8, 3], wide: 2.2, high: 1.5 },
    { at: [-3, 9, -1], wide: 2.2, high: 1.4 },
    { at: [1, 8, -3], wide: 2.1, high: 1.4 },
];

/** An old poplar in autumn. `side` mirrors the crown, so that the two trees are no copies. */
export function buildTreeIsland(canvas, { x, z, side }) {
    layBed(canvas, x, z);
    const at = ([dx, dy, dz]) => [x + dx * side, GROUND + dy, z + dz * side];
    CLOUDS.forEach((cloud) => growCloud(canvas, at(cloud.at), cloud));
    [...TRUNK, ...BRANCHES].forEach((place) => canvas.set(...at(place), "poplar_wood[axis=y]"));
    ROOTS.forEach(([dx, dz, facing]) => canvas.set(x + dx, GROUND + 2, z + dz, `poplar_stairs[facing=${facing}]`));
}

function layBed(canvas, x, z) {
    for (let dx = -4; dx <= 4; dx++) {
        for (let dz = -4; dz <= 4; dz++) {
            const distance = Math.hypot(dx, dz);
            if (distance < BED) {
                canvas.set(x + dx, GROUND + 1, z + dz, "moss_block");
                const plant = PLANTS[Math.floor(chance(x + dx, z + dz, SEED) * PLANTS.length)];
                canvas.set(x + dx, GROUND + 2, z + dz, plant);
            } else if (distance < RIM) {
                canvas.set(x + dx, GROUND + 1, z + dz, seatAt(dx, dz));
            }
        }
    }
}

/** The rim is a seat all around, the corners are solid. */
function seatAt(dx, dz) {
    if (Math.abs(dx) === Math.abs(dz)) {
        return "polished_tuff";
    }
    const facing = Math.abs(dx) > Math.abs(dz) ? (dx > 0 ? "west" : "east") : dz > 0 ? "north" : "south";
    return `polished_tuff_stairs[facing=${facing}]`;
}

function growCloud(canvas, [x, y, z], { wide, high }) {
    const reach = Math.ceil(wide);
    canvas.fill([x - reach, y - 2, z - reach], [x + reach, y + 2, z + reach], (px, py, pz) => {
        const distance = Math.hypot((px - x) / wide, (py - y) / high, (pz - z) / wide);
        const isEdge = distance > 0.8 && chance(px + py * 31, pz, SEED) < 0.3;
        if (distance > 1 || isEdge) {
            return canvas.get(px, py, pz).text;
        }
        return py < y && chance(px, pz + py * 17, SEED + 1) < 0.5 ? "orange_poplar_leaves" : "yellow_poplar_leaves";
    });
}
