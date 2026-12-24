import { eachColumn, pick } from "./ground.js";

const SEAT_HALF = 1;
const SEED = 77;

/** Find 8: a swing below the ship, on trodden earth between flowers. */
export function buildSwing(canvas, { x, z, ground, isHull }) {
    layClearing(canvas, x, z, ground);
    const seat = ground + 1;
    for (let dz = -SEAT_HALF; dz <= SEAT_HALF; dz++) {
        canvas.set(x, seat, z + dz, "spruce_trapdoor[facing=east,half=top]");
    }
    const beam = hullAbove(x, z, seat, isHull) - 1;
    canvas.fill([x, beam, z - 2], [x, beam, z + 2], "stripped_dark_oak_log[axis=z]");
    for (const side of [-SEAT_HALF, SEAT_HALF]) {
        canvas.fill([x, seat + 1, z + side], [x, beam - 1, z + side], "iron_chain[axis=y]");
    }
    canvas.set(x, beam - 1, z - 2, "lantern[hanging=true]");
    canvas.set(x, beam - 1, z + 2, "lantern[hanging=true]");
    return [{ name: "swing below the bowsprit, front", at: [x + 1, seat, z] }, { name: "swing below the bowsprit, back", at: [x - 1, seat, z] }];
}

function hullAbove(x, z, from, isHull) {
    let y = from;
    while (!isHull(x, y, z)) {
        y++;
    }
    return y;
}

function layClearing(canvas, x, z, ground) {
    eachColumn({ x, z }, 4.2, (cell) => {
        if (!canvas.allows(cell.x, ground + 1, cell.z) || !canvas.isAir(cell.x, ground + 1, cell.z) || canvas.get(cell.x, ground, cell.z).name !== "grass_block") {
            return;
        }
        const isTrodden = Math.hypot(cell.dx * 0.7, cell.dz) < 1.9;
        canvas.set(cell.x, ground, cell.z, isTrodden ? "coarse_dirt" : "moss_block");
        if (cell.distance > 2.9) {
            canvas.set(cell.x, ground + 1, cell.z, pick(["fern", "oxeye_daisy", "short_grass", "blue_orchid", "short_grass"], cell.x, cell.z, SEED));
        }
    });
}
