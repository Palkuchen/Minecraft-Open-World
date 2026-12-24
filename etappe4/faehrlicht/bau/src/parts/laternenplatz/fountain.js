import { GROUND } from "./site.js";

const RADIUS = 2.6;
const BASIN = 1.9;

export function buildFountain(canvas, { x, z }) {
    for (let dx = -3; dx <= 3; dx++) {
        for (let dz = -3; dz <= 3; dz++) {
            const distance = Math.hypot(dx, dz);
            if (distance < BASIN) {
                canvas.set(x + dx, GROUND, z + dz, "polished_tuff");
                canvas.set(x + dx, GROUND + 1, z + dz, "water");
            } else if (distance < RADIUS) {
                const isCorner = Math.abs(dx) === Math.abs(dz);
                canvas.set(x + dx, GROUND + 1, z + dz, isCorner ? "chiseled_tuff_bricks" : rimAt(dx, dz));
            }
        }
    }
    raiseMast(canvas, x, z);
}

/** The lip hangs out over a narrow foot. */
function rimAt(dx, dz) {
    const facing = Math.abs(dx) > Math.abs(dz) ? (dx > 0 ? "west" : "east") : dz > 0 ? "north" : "south";
    return `polished_tuff_stairs[facing=${facing},half=top]`;
}

function raiseMast(canvas, x, z) {
    canvas.set(x, GROUND + 1, z, "polished_tuff");
    canvas.set(x, GROUND + 2, z, "chiseled_tuff_bricks");
    canvas.fill([x, GROUND + 3, z], [x, GROUND + 4, z], "polished_tuff_wall");
    canvas.set(x, GROUND + 5, z, "dark_oak_fence");
    for (const [dx, dz, facing] of [[1, 0, "west"], [-1, 0, "east"], [0, 1, "north"], [0, -1, "south"]]) {
        canvas.set(x + dx, GROUND + 5, z + dz, "dark_oak_fence");
        canvas.set(x + dx, GROUND + 4, z + dz, "lantern[hanging=true]");
        canvas.set(x + dx, GROUND + 6, z + dz, `dark_oak_stairs[facing=${facing}]`);
    }
    canvas.set(x, GROUND + 6, z, "dark_oak_planks");
    canvas.set(x, GROUND + 7, z, "dark_oak_slab");
}
