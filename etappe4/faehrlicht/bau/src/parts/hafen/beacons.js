import { MOLES, MOLE_RADIUS, polar } from "../../../../entwurf/src/plan.js";
import { DECK, SEA, SEABED, chance } from "./timber.js";

const HEAD_RADIUS = 4.4;
const RUBBLE_RADIUS = 5.9;
const MASONRY = ["stone_bricks", "stone_bricks", "andesite", "stone_bricks", "cracked_stone_bricks"];
const RUBBLE = ["stone", "andesite", "cobblestone", "stone"];
const GRAIN = 351;

const pick = (list, x, y, z) => list[Math.floor(chance(x + y * 57, z, GRAIN) * list.length)];

/** North is a broad white light with a warm roof, south a slim orange one with a green point. */
export function buildBeacons(canvas) {
    const [north, south] = MOLES.map((mole) => {
        const { x, z } = polar(MOLE_RADIUS, mole.to);
        return { x: Math.round(x), z: Math.round(z) };
    });
    [north, south].forEach((head) => layHead(canvas, head));
    buildBroadLight(canvas, north);
    buildSlimLight(canvas, south);
    hideBottle(canvas, north);
    return [
        { name: "Molenkopf Nord", at: [north.x - 3, DECK + 1, north.z - 1] },
        { name: "Molenkopf Süd", at: [south.x - 3, DECK + 1, south.z] },
        { name: "Flaschenpost", at: [north.x + 1, SEA + 1, north.z + 4] },
    ];
}

function disc(canvas, { x, z }, y, radius, state) {
    const reach = Math.ceil(radius);
    for (let dx = -reach; dx <= reach; dx++) {
        for (let dz = -reach; dz <= reach; dz++) {
            if (Math.hypot(dx, dz) <= radius) {
                canvas.set(x + dx, y, z + dz, typeof state === "function" ? state(x + dx, y, z + dz, Math.hypot(dx, dz)) : state);
            }
        }
    }
}

/** Steps of masonry that lean against a round body. */
function ring(canvas, { x, z }, y, inner, outer, state) {
    disc(canvas, { x, z }, y, outer, (px, py, pz, distance) => {
        if (distance <= inner) {
            return canvas.get(px, py, pz).text;
        }
        const [dx, dz] = [px - x, pz - z];
        const facing = Math.abs(dx) > Math.abs(dz) ? (dx > 0 ? "west" : "east") : dz > 0 ? "north" : "south";
        return `${state}`.replace("IN", facing);
    });
}

function layHead(canvas, head) {
    for (let y = SEABED + 1; y <= SEA; y++) {
        disc(canvas, head, y, RUBBLE_RADIUS - Math.max(0, y - SEA + 2) * 0.35, (px, py, pz, distance) => {
            const top = SEA - Math.floor(chance(px, pz, GRAIN + 1) * 3);
            return distance <= HEAD_RADIUS || py <= top ? pick(distance <= HEAD_RADIUS ? MASONRY : RUBBLE, px, py, pz) : canvas.get(px, py, pz).text;
        });
    }
    disc(canvas, head, DECK - 1, HEAD_RADIUS, (px, py, pz) => pick(MASONRY, px, py, pz));
    disc(canvas, head, DECK, HEAD_RADIUS, (px, py, pz, distance) => (distance > HEAD_RADIUS - 1 ? "polished_andesite" : pick(["stone_bricks", "andesite", "stone_bricks"], px, py, pz)));
}

function buildBroadLight(canvas, head) {
    const bands = ["polished_andesite", "calcite", "calcite", "orange_terracotta", "orange_terracotta", "calcite", "calcite"];
    bands.forEach((band, up) => disc(canvas, head, DECK + 1 + up, 2.3, band));
    ring(canvas, head, DECK + 1, 2.3, 3.2, "stone_brick_stairs[facing=IN]");
    const gallery = DECK + 1 + bands.length;
    disc(canvas, head, gallery, 2.3, "stone_bricks");
    ring(canvas, head, gallery, 2.3, 3.2, "stone_brick_stairs[facing=IN,half=top]");
    ring(canvas, head, gallery + 1, 2.3, 3.2, "spruce_fence");
    lightRoom(canvas, head, gallery + 1, 2);
    const roof = gallery + 3;
    disc(canvas, head, roof, 1.5, "waxed_cut_copper");
    ring(canvas, head, roof, 1.5, 2.3, "waxed_cut_copper_stairs[facing=IN]");
    disc(canvas, head, roof + 1, 1, "waxed_cut_copper_slab");
    canvas.set(head.x, roof + 1, head.z, "waxed_cut_copper");
    canvas.set(head.x, roof + 2, head.z, "stone_brick_wall");
    dressDoor(canvas, head, -2, "spruce");
    canvas.set(head.x + 2, DECK + 4, head.z, "glass");
    canvas.set(head.x, DECK + 6, head.z - 2, "glass");
}

/** Glass around a warm light, held by posts at the corners. */
function lightRoom(canvas, { x, z }, bottom, height) {
    for (let y = bottom; y < bottom + height; y++) {
        for (let dx = -1; dx <= 1; dx++) {
            for (let dz = -1; dz <= 1; dz++) {
                canvas.set(x + dx, y, z + dz, dx && dz ? "stripped_dark_oak_log[axis=y]" : "glass");
            }
        }
        canvas.set(x, y, z, "ochre_froglight");
    }
}

function dressDoor(canvas, head, face, wood) {
    canvas.set(head.x + face, DECK + 1, head.z, `${wood}_door[facing=east,half=lower]`);
    canvas.set(head.x + face, DECK + 2, head.z, `${wood}_door[facing=east,half=upper]`);
    canvas.set(head.x + face - 1, DECK + 1, head.z, "air");
    canvas.set(head.x + face - 1, DECK + 3, head.z, `${wood}_stairs[facing=east,half=top]`);
}

function buildSlimLight(canvas, head) {
    disc(canvas, head, DECK + 1, 2.3, "stone_bricks");
    ring(canvas, head, DECK + 1, 1.5, 2.3, "stone_brick_stairs[facing=IN]");
    const bands = ["orange_terracotta", "orange_terracotta", "calcite", "orange_terracotta", "orange_terracotta", "orange_terracotta", "calcite", "orange_terracotta"];
    bands.forEach((band, up) => disc(canvas, head, DECK + 1 + up, 1.5, band));
    const gallery = DECK + 1 + bands.length;
    disc(canvas, head, gallery, 1.5, "polished_andesite");
    ring(canvas, head, gallery, 1.5, 2.3, "stone_brick_stairs[facing=IN,half=top]");
    ring(canvas, head, gallery + 1, 1.5, 2.3, "spruce_fence");
    lightRoom(canvas, head, gallery + 1, 2);
    const roof = gallery + 3;
    disc(canvas, head, roof, 1.5, "waxed_oxidized_cut_copper");
    ring(canvas, head, roof, 1.5, 2.3, "waxed_oxidized_cut_copper_stairs[facing=IN]");
    disc(canvas, head, roof + 1, 1, "waxed_oxidized_cut_copper");
    canvas.set(head.x, roof + 2, head.z, "waxed_oxidized_cut_copper");
    canvas.set(head.x, roof + 3, head.z, "stone_brick_wall");
    canvas.fill([head.x - 2, DECK + 1, head.z], [head.x - 2, gallery, head.z], "ladder[facing=west]");
}

/** Steps on the harbour side lead down to a ledge at the water. The bottle lies in a niche below the bench. */
function hideBottle(canvas, { x, z }) {
    const [ledge, wall] = [z + 4, z + 3];
    for (let y = SEABED + 1; y <= SEA; y++) {
        canvas.fill([x - 3, y, ledge], [x + 3, y, ledge], (px, py, pz) => pick(MASONRY, px, py, pz));
        canvas.fill([x - 2, y, ledge + 1], [x + 3, y, ledge + 1], (px, py, pz) => (Math.abs(px - x) < 4 ? pick(MASONRY, px, py, pz) : "water"));
    }
    canvas.fill([x - 3, SEA + 1, ledge], [x + 3, DECK, ledge + 1], "air");
    canvas.set(x - 3, SEA + 1, ledge, "stone_bricks");
    canvas.set(x - 3, DECK, ledge, "polished_andesite");
    canvas.set(x - 2, SEA + 1, ledge, "stone_bricks");
    canvas.set(x - 2, DECK, ledge, "stone_brick_stairs[facing=west]");
    canvas.set(x - 1, SEA + 1, ledge, "stone_brick_stairs[facing=west]");
    canvas.fill([x, SEA + 1, wall - 1], [x + 2, DECK, wall], "air");
    canvas.fill([x, DECK + 1, wall], [x + 2, DECK + 1, wall], "stone_brick_slab");
    canvas.set(x + 1, SEA + 1, wall, "green_stained_glass");
    canvas.set(x + 1, DECK, wall, "candle[lit=true]");
}
