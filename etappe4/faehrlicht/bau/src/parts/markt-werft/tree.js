import { chance } from "../../../../entwurf/src/noise.js";
import { DECK, MARKET } from "./site.js";

const SEED = 407;
const RIM = [[1, 0, "west"], [-1, 0, "east"], [0, 1, "north"], [0, -1, "south"]];
const WOOD = [[0, 1, 0], [0, 2, 0], [0, 3, 0], [0, 4, 0], [1, 5, 0], [0, 5, 0], [1, 6, 0], [1, 7, 0], [1, 8, 0], [2, 7, 0], [3, 7, 1], [0, 6, -1], [0, 7, -1], [0, 7, -2], [-1, 6, 0], [-1, 7, 0], [-2, 7, 0], [0, 6, 1], [0, 7, 1], [0, 7, 2]];
/** Middle and radii of every cloud of leaves. */
const CLOUDS = [
    { at: [1, 9, 0], wide: 2.8, high: 1.8 },
    { at: [3, 8, 1], wide: 2, high: 1.3 },
    { at: [-2, 8, 0], wide: 2.3, high: 1.4 },
    { at: [0, 8, 2], wide: 2.1, high: 1.3 },
    { at: [0, 8, -3], wide: 2, high: 1.3 },
];
const LIGHTS = [[-2, 6, 0], [0, 6, 2], [2, 6, 0]];

/** A young poplar in a tub, with a bench around it. */
export function buildTree(canvas) {
    const at = ([dx, dy, dz]) => [MARKET.x + dx, DECK + dy, MARKET.z + dz];
    CLOUDS.forEach((cloud) => growCloud(canvas, at(cloud.at), cloud));
    WOOD.forEach((place) => canvas.set(...at(place), "poplar_wood[axis=y]"));
    canvas.set(...at([0, 0, 0]), "coarse_dirt");
    for (const [dx, dz, facing] of RIM) {
        canvas.set(...at([dx, 1, dz]), `dark_oak_stairs[facing=${facing}]`);
    }
    for (const [dx, dz] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) {
        canvas.set(...at([dx, 1, dz]), "stripped_spruce_wood");
    }
    canvas.set(...at([1, 2, -1]), "potted_azure_bluet");
    canvas.set(...at([-1, 2, 1]), "potted_fern");
    LIGHTS.forEach((place) => canvas.set(...at(place), "lantern[hanging=true]"));
}

function growCloud(canvas, [x, y, z], { wide, high }) {
    const reach = Math.ceil(wide);
    for (let dx = -reach; dx <= reach; dx++) {
        for (let dy = -2; dy <= 2; dy++) {
            for (let dz = -reach; dz <= reach; dz++) {
                const distance = Math.hypot(dx / wide, dy / high, dz / wide);
                const isLoose = distance > 0.8 && chance(x + dx + dy * 31, z + dz, SEED) < 0.25;
                if (distance <= 1 && !isLoose) {
                    const isShade = dy < 0 && chance(x + dx, z + dz, SEED + 1) < 0.5;
                    canvas.set(x + dx, y + dy, z + dz, isShade ? "orange_poplar_leaves" : "yellow_poplar_leaves");
                }
            }
        }
    }
}
