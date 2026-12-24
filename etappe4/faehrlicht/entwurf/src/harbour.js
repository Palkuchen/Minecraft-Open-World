import { M } from "./materials.js";
import { AREAS, CRANE, FERRY, FISHING_PIER, LEVELS, MOLES, MOLE_RADIUS, PIER, SEA_LEVEL, SHIPYARD, polar } from "./plan.js";

const DECK = LEVELS[0].ground;
const SEABED = 50;
const POST_EVERY = 8;
const STALLS = [
    { angle: 20, cloth: M.clothAmber },
    { angle: 92, cloth: M.clothTeal },
    { angle: 164, cloth: M.cloth },
    { angle: 236, cloth: M.clothRose },
    { angle: 308, cloth: M.clothAmber },
];
const STALL_DISTANCE = 10;
const BOATS = [
    { x: -30, z: -24 },
    { x: -38, z: 14 },
    { x: -24, z: 27 },
    { x: 14, z: -36 },
    { x: -46, z: -14 },
];

export function buildHarbour(grid) {
    buildPier(grid);
    buildMarketDeck(grid);
    buildCrane(grid);
    buildFishingPier(grid);
    buildShipyard(grid);
    buildFerry(grid);
    MOLES.forEach((mole) => buildBeacon(grid, polar(MOLE_RADIUS, mole.to)));
    BOATS.forEach((boat) => buildHull(grid, { ...boat, halfLength: 4, halfWidth: 1.8, keel: SEA_LEVEL, depth: 1, material: M.deck }));
}

function post(grid, x, z, lamp = true) {
    grid.fill(x, SEABED, z, x, DECK, z, M.frameDark);
    grid.set(x, DECK + 1, z, M.post);
    if (lamp) {
        grid.set(x, DECK + 2, z, M.lamp);
    }
}

function buildPier(grid) {
    const { from, to, halfWidth } = PIER;
    grid.fill(from, DECK, -halfWidth, to, DECK, halfWidth, M.deck);
    grid.fill(to - 5, DECK, -5, to, DECK, 5, M.deck);
    for (let x = to; x >= from; x -= POST_EVERY) {
        const side = x === to ? 6 : halfWidth + 1;
        post(grid, x, -side);
        post(grid, x, side);
    }
}

function buildMarketDeck(grid) {
    const deck = AREAS.find((area) => area.id === "marktdeck");
    grid.disc(deck.x, DECK, deck.z, deck.radius, M.deck);
    grid.ring(deck.x, DECK, deck.z, deck.radius, M.deckDark);
    grid.ring(deck.x, DECK, deck.z, 5, M.deckDark);
    for (let angle = 0; angle < 360; angle += 30) {
        const spot = around(deck, deck.radius - 0.6, angle);
        if (Math.hypot(spot.x, spot.z) < LEVELS[0].inner) {
            post(grid, spot.x, spot.z, angle % 60 === 0);
        }
    }
    for (const { angle, cloth } of STALLS) {
        buildStall(grid, around(deck, STALL_DISTANCE, angle), cloth);
    }
    grid.disc(deck.x, DECK + 1, deck.z, 2, M.step);
    grid.fill(deck.x, DECK + 2, deck.z, deck.x, DECK + 7, deck.z, M.trunk);
    crown(grid, deck.x, DECK + 9, deck.z, 4, 3, M.leafOrange);
}

function around({ x, z }, distance, angle) {
    const turn = (angle * Math.PI) / 180;
    return { x: Math.round(x + distance * Math.cos(turn)), z: Math.round(z + distance * Math.sin(turn)) };
}

function buildStall(grid, { x, z }, cloth) {
    for (const [dx, dz] of [[-2, -2], [-2, 2], [2, -2], [2, 2]]) {
        grid.fill(x + dx, DECK + 1, z + dz, x + dx, DECK + 3, z + dz, M.post);
    }
    grid.fill(x - 1, DECK + 1, z - 2, x + 1, DECK + 1, z - 2, M.deckDark);
    grid.fill(x - 1, DECK + 1, z + 2, x + 1, DECK + 1, z + 2, M.deckDark);
    grid.set(x, DECK + 2, z - 2, M.straw);
    for (let dz = -3; dz <= 3; dz++) {
        const stripe = dz % 2 === 0 ? cloth : M.cloth;
        grid.fill(x - 3, DECK + 4, z + dz, x + 3, DECK + 4, z + dz, stripe);
        grid.fill(x - 1, DECK + 5, z + dz, x + 1, DECK + 5, z + dz, stripe);
    }
    grid.set(x, DECK + 3, z, M.lamp);
}

function buildCrane(grid) {
    const { x, z } = CRANE;
    grid.fill(x - 2, DECK + 1, z - 2, x + 2, DECK + 6, z + 2, M.frame);
    grid.fill(x - 1, DECK + 2, z - 3, x + 1, DECK + 4, z + 3, M.deckDark);
    grid.fill(x - 3, DECK + 7, z - 3, x + 3, DECK + 7, z + 3, M.roofSlate);
    grid.fill(x - 2, DECK + 8, z - 2, x + 2, DECK + 8, z + 2, M.roofSlate);
    for (let step = 0; step <= 10; step++) {
        grid.fill(x + step, DECK + 9 + Math.floor(step / 2), z, x + step, DECK + 10 + Math.floor(step / 2), z, M.frameDark);
    }
    grid.fill(x + 10, DECK + 4, z, x + 10, DECK + 13, z, M.rope);
    grid.fill(x + 9, DECK + 2, z - 1, x + 11, DECK + 3, z + 1, M.straw);
}

function buildFishingPier(grid) {
    const { angle, from, to, halfWidth } = FISHING_PIER;
    for (let radius = from; radius >= to; radius -= 0.5) {
        const { x, z } = polar(radius, angle);
        for (let dx = -halfWidth; dx <= halfWidth; dx++) {
            for (let dz = -halfWidth; dz <= halfWidth; dz++) {
                grid.set(Math.round(x) + dx, DECK, Math.round(z) + dz, M.deck);
            }
        }
    }
    for (let radius = to; radius < LEVELS[0].inner; radius += POST_EVERY) {
        const { x, z } = polar(radius, angle);
        post(grid, Math.round(x) + halfWidth + 1, Math.round(z) + halfWidth);
    }
}

export function buildHull(grid, { x, z, halfLength, halfWidth, keel, depth, material }) {
    for (let along = -halfLength; along <= halfLength; along++) {
        const width = halfWidth * Math.sqrt(1 - (along / (halfLength + 0.5)) ** 4);
        const sheer = Math.round(2 * (along / halfLength) ** 4);
        for (let across = -Math.ceil(halfWidth); across <= Math.ceil(halfWidth); across++) {
            if (Math.abs(across) > width) {
                continue;
            }
            const bottom = Math.round(depth * (Math.abs(across) / width) ** 2);
            const rim = Math.abs(across) + 1 > width;
            grid.fill(x + along, keel + bottom, z + across, x + along, keel + (rim ? depth + sheer : bottom), z + across, material);
        }
    }
}

/** A half finished boat: ribs along the whole length, planks only at the bottom. */
function buildShipyard(grid) {
    const { x, z, halfLength, halfWidth } = SHIPYARD;
    grid.fill(x - halfLength - 2, SEA_LEVEL, z - 7, x + halfLength + 1, DECK, z + 7, M.wall);
    grid.fill(x - halfLength - 1, DECK, z - 6, x + halfLength, DECK, z + 6, M.deck);
    buildHull(grid, { x, z, halfLength, halfWidth, keel: DECK + 2, depth: 2, material: M.keel });
    for (let along = -halfLength + 1; along < halfLength; along += 3) {
        const width = Math.round(halfWidth * Math.sqrt(1 - (along / halfLength) ** 4));
        for (const side of [-1, 1]) {
            grid.fill(x + along, DECK + 3, z + side * width, x + along, DECK + 8, z + side * width, M.frame);
        }
        grid.fill(x + along, DECK + 1, z, x + along, DECK + 1, z, M.frameDark);
    }
    for (const end of [-halfLength, halfLength]) {
        grid.fill(x + end, DECK + 2, z, x + end, DECK + 9, z, M.frame);
    }
    for (const side of [-7, 7]) {
        for (let along = -halfLength; along <= halfLength; along += 6) {
            grid.fill(x + along, DECK + 1, z + side, x + along, DECK + 7, z + side, M.frameDark);
        }
        grid.fill(x - halfLength, DECK + 5, z + side, x + halfLength, DECK + 5, z + side, M.deckDark);
    }
}

function buildFerry(grid) {
    const { x, z, halfLength, halfWidth } = FERRY;
    buildHull(grid, { x, z, halfLength, halfWidth, keel: SEA_LEVEL - 2, depth: 5, material: M.frameDark });
    for (let along = -halfLength + 1; along < halfLength; along++) {
        const width = halfWidth * Math.sqrt(1 - (along / (halfLength + 0.5)) ** 4) - 1;
        for (let across = -Math.floor(width); across <= Math.floor(width); across++) {
            grid.set(x + along, DECK, z + across, M.deck);
        }
    }
    grid.fill(x - halfLength, DECK + 1, z - 1, x - halfLength + 1, DECK + 5, z + 1, M.air);
    grid.fill(x - halfLength - 2, DECK, z - 1, x - halfLength, DECK, z + 1, M.deckDark);
    grid.fill(x + 6, DECK + 1, z - 3, x + 11, DECK + 4, z + 3, M.plasterWarm);
    grid.fill(x + 5, DECK + 5, z - 4, x + 12, DECK + 5, z + 4, M.roofOrange);
    grid.fill(x + 5, DECK + 2, z - 1, x + 6, DECK + 3, z + 1, M.glow);
    grid.fill(x, DECK, z, x, DECK + 20, z, M.trunk);
    for (let y = 6; y <= 18; y++) {
        const half = 7 - Math.floor(Math.abs(y - 10) / 3);
        const belly = y > 7 && y < 16 ? 2 : 1;
        grid.fill(x - belly, DECK + y, z - half, x - belly, DECK + y, z + half, y % 5 === 0 ? M.clothAmber : M.cloth);
    }
    for (const end of [-halfLength + 3, halfLength - 1]) {
        grid.set(x + end, DECK + 3, z + 2, M.lamp);
        grid.set(x + end, DECK + 3, z - 2, M.lamp);
    }
}

function buildBeacon(grid, place) {
    const [x, z] = [Math.round(place.x), Math.round(place.z)];
    grid.disc(x, DECK, z, 4.5, M.paving);
    grid.fill(x - 1, DECK + 1, z - 1, x + 1, DECK + 6, z + 1, M.ivory);
    grid.fill(x - 1, DECK + 4, z - 1, x + 1, DECK + 4, z + 1, M.terracotta);
    grid.fill(x - 1, DECK + 7, z - 1, x + 1, DECK + 8, z + 1, M.lens);
    grid.fill(x - 2, DECK + 9, z - 2, x + 2, DECK + 9, z + 2, M.copper);
    grid.set(x, DECK + 10, z, M.copper);
}

export function crown(grid, x, y, z, radius, height, material) {
    for (let dy = -height; dy <= height; dy++) {
        for (let dx = -radius; dx <= radius; dx++) {
            for (let dz = -radius; dz <= radius; dz++) {
                if ((dx / radius) ** 2 + (dz / radius) ** 2 + (dy / height) ** 2 <= 1.05) {
                    grid.setIfAir(x + dx, y + dy, z + dz, material);
                }
            }
        }
    }
}
