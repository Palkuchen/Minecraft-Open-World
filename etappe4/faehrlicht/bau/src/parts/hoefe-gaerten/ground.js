import { chance } from "../../../../entwurf/src/noise.js";
import { AREAS, LEVELS } from "../../../../entwurf/src/plan.js";

export const pick = (list, x, z, seed) => list[Math.floor(chance(x, z, seed) * list.length)];

/** Middle, radius and floor of a place from the plan. */
export function site(id) {
    const area = AREAS.find((entry) => entry.id === id);
    return { ...area, ground: LEVELS[area.level].ground };
}

/** Visits every column of a disc with its place relative to the middle. */
export function eachColumn({ x, z }, radius, visit) {
    const reach = Math.ceil(radius);
    for (let dz = -reach; dz <= reach; dz++) {
        for (let dx = -reach; dx <= reach; dx++) {
            const distance = Math.hypot(dx, dz);
            if (distance <= radius) {
                visit({ x: x + dx, z: z + dz, dx, dz, distance });
            }
        }
    }
}

/** Removes plants and bushes of the shell from the floor of a place. */
export function clear(canvas, place, radius, height = 6) {
    eachColumn(place, radius, ({ x, z }) => canvas.fill([x, place.ground + 1, z], [x, place.ground + height, z], "air"));
}

/** A round bush whose rows shrink towards the top. */
export function bush(canvas, [x, y, z], radius, leaf) {
    for (let dy = 0; dy <= radius; dy++) {
        const wide = Math.sqrt(radius ** 2 - dy ** 2) + 0.3;
        eachColumn({ x, z }, wide, (column) => {
            if (canvas.allows(column.x, y + dy, column.z)) {
                canvas.setIfAir(column.x, y + dy, column.z, typeof leaf === "function" ? leaf(column.x, column.z) : leaf);
            }
        });
    }
}

/** A post on a stone foot with a small roof and lanterns on two arms. */
export function gardenLamp(canvas, [x, ground, z], axis = "z") {
    const [dx, dz] = axis === "x" ? [1, 0] : [0, 1];
    canvas.set(x, ground + 1, z, "polished_tuff_wall");
    canvas.fill([x, ground + 2, z], [x, ground + 4, z], "spruce_fence");
    canvas.set(x, ground + 5, z, "spruce_slab");
    for (const side of [-1, 1]) {
        canvas.set(x + dx * side, ground + 4, z + dz * side, "spruce_fence");
        canvas.set(x + dx * side, ground + 3, z + dz * side, "lantern[hanging=true]");
        canvas.set(x + dx * side, ground + 5, z + dz * side, "spruce_slab");
    }
}
