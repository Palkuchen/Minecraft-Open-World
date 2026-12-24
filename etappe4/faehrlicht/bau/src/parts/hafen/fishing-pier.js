import { FISHING_PIER, LEVELS, polar } from "../../../../entwurf/src/plan.js";
import { DECK, SEA, chance, pile, wet } from "./timber.js";

const ANGLE = (FISHING_PIER.angle * Math.PI) / 180;
const INNER = LEVELS[0].inner;
const PLACE = { from: FISHING_PIER.to - 1, to: FISHING_PIER.to + 4, half: 2.6 };
const SUNK = [[43, 47], [53, 57]];
const POST_EVERY = 6;
const GRAIN = 331;
const WORN = 0.08;

/** The jetty wanders a little to both sides on its way out. */
const sway = (along) => 1.7 * Math.sin((along - FISHING_PIER.to) / 5) * Math.min(1, (INNER - along) / 6);

function position(x, z) {
    const [dirX, dirZ] = [-Math.cos(ANGLE), -Math.sin(ANGLE)];
    const along = x * dirX + z * dirZ;
    return { along, aside: x * -dirZ + z * dirX - sway(along) };
}

function place(along, aside) {
    const [dirX, dirZ] = [-Math.cos(ANGLE), -Math.sin(ANGLE)];
    const across = aside + sway(along);
    return { x: Math.round(along * dirX - across * dirZ), z: Math.round(along * dirZ + across * dirX) };
}

const isPlace = (along) => along <= PLACE.to;

export function buildFishingPier(canvas) {
    layBoards(canvas);
    setPosts(canvas);
    furnishPlace(canvas);
    const end = place(FISHING_PIER.to + 1, 0);
    return [
        { name: "Ende des Angelstegs", at: [end.x, DECK + 1, end.z] },
    ];
}

function layBoards(canvas) {
    const far = polar(INNER, FISHING_PIER.angle);
    for (let x = Math.floor(far.x) - 4; x <= -12; x++) {
        for (let z = 22; z <= far.z + 6; z++) {
            const { along, aside } = position(x, z);
            const half = isPlace(along) ? PLACE.half : FISHING_PIER.halfWidth + 0.45;
            if (along < PLACE.from || Math.hypot(x, z) >= INNER || Math.abs(aside) > half) {
                continue;
            }
            const sunk = SUNK.some(([from, to]) => along >= from && along <= to);
            const wood = chance(x, z, GRAIN) < WORN ? "oak" : "spruce";
            canvas.set(x, DECK, z, sunk ? `${wood}_slab` : `${wood}_planks`);
            if (Math.abs(aside) < 0.5) {
                canvas.set(x, DECK - 1, z, "spruce_log[axis=z]");
            }
        }
    }
}

function setPosts(canvas) {
    for (let along = PLACE.to + 1, side = 1; along < INNER - 2; along += POST_EVERY / 2, side = -side) {
        const { x, z } = place(along, side * 2.2);
        const tall = Math.round(chance(x, z, GRAIN + 1) * 2);
        pile(canvas, x, z, DECK + 1);
        canvas.set(x, DECK + 2, z, tall === 0 ? "spruce_slab" : "spruce_fence");
        if (tall > 0) {
            canvas.set(x, DECK + 3, z, tall === 2 ? "lantern" : "spruce_fence");
        }
    }
}

function furnishPlace(canvas) {
    const { x, z } = place(FISHING_PIER.to + 1, 0);
    for (const [dx, dz] of [[-3, 2], [2, 2], [-2, -3], [3, -2]]) {
        pile(canvas, x + dx, z + dz, DECK + (dx < 0 ? 1 : 0));
    }
    canvas.fill([x + 3, DECK + 1, z - 2], [x + 3, DECK + 3, z - 2], "spruce_fence");
    canvas.set(x + 3, DECK + 4, z - 2, "lantern");
    canvas.set(x - 1, DECK + 1, z - 2, "spruce_stairs[facing=south]");
    canvas.set(x + 1, DECK + 1, z - 2, "water_cauldron[level=2]");
    canvas.set(x + 2, DECK + 1, z, "barrel[facing=up]");
    canvas.set(x + 2, DECK + 1, z + 1, "barrel[facing=west]");
    canvas.set(x + 2, DECK + 2, z + 1, "potted_fern");
    canvas.set(x - 2, DECK + 1, z + 1, "mangrove_roots");
    canvas.set(x - 2, DECK + 2, z + 1, "mangrove_roots");
    canvas.set(x - 2, DECK + 1, z, "composter[level=0]");
    const rod = z - 3;
    canvas.set(x, DECK, rod, "spruce_slab[type=top]");
    canvas.set(x, DECK + 1, rod, "spruce_fence");
    canvas.fill([x, DECK + 2, rod], [x, DECK + 2, rod - 2], "spruce_fence");
    canvas.fill([x, SEA + 1, rod - 2], [x, DECK + 1, rod - 2], "iron_chain[axis=y]");
    canvas.set(x, SEA, rod - 2, wet("iron_chain[axis=y]"));
}
