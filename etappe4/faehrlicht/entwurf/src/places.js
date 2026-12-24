import { crown } from "./harbour.js";
import { M } from "./materials.js";
import { AREAS, LAND_GATE, LEVELS, SQUARE, WEST_GATE } from "./plan.js";

const LAMP_HEIGHT = 5;

export function buildPlaces(grid) {
    buildSquare(grid);
    buildLandGate(grid);
    const area = Object.fromEntries(AREAS.map((entry) => [entry.id, entry]));
    buildTrainingYard(grid, area.uebungshof);
    buildSkittleGarden(grid, area.kegelgarten);
    buildLanternPond(grid, area.lichterteich);
    buildBowsprit(grid, area.bugspriet);
    buildWestGate(grid);
}

export function lampPost(grid, x, ground, z) {
    grid.fill(x, ground + 1, z, x, ground + 2, z, M.post);
    grid.fill(x, ground + 3, z, x, ground + LAMP_HEIGHT - 1, z, M.post);
    grid.set(x, ground + LAMP_HEIGHT, z, M.lamp);
}

/** The middle stays free. Planters, benches and the well stand at the sides. */
function buildSquare(grid) {
    const ground = LEVELS[2].ground;
    for (const radius of [6, 11]) {
        grid.ring(-130, ground, 0, radius, M.pavingWarm);
    }
    for (const z of [-15, 15]) {
        grid.disc(-124, ground + 1, z, 3, M.step);
        grid.disc(-124, ground + 1, z, 2, M.hedge);
        grid.fill(-124, ground + 1, z, -124, ground + 6, z, M.trunk);
        crown(grid, -124, ground + 8, z, 4, 3, M.leafGold);
        lampPost(grid, -121, ground, z > 0 ? z - 6 : z + 6);
        lampPost(grid, -139, ground, z > 0 ? z + 3 : z - 3);
    }
    grid.disc(-133, ground + 1, 10, 2.6, M.step);
    grid.disc(-133, ground + 1, 10, 1.5, M.water);
    grid.fill(-133, ground + 1, 10, -133, ground + 3, 10, M.step);
    grid.set(-133, ground + 4, 10, M.lamp);
    for (const z of [-18, -13]) {
        grid.fill(-139, ground + 1, z, -139, ground + 5, z, M.post);
    }
    grid.fill(-139, ground + 2, -17, -139, ground + 4, -14, M.plasterWarm);
    grid.fill(-140, ground + 5, -19, -137, ground + 5, -12, M.roofBrown);
}

/** Two bent ribs of a ship. Further gates find room left and right along the wall. */
function buildLandGate(grid) {
    const ground = LEVELS[2].ground;
    const { x, z } = LAND_GATE;
    grid.fill(x - 3, ground, z - 8, x + 4, ground, z + 8, M.pavingWarm);
    grid.fill(x - 2, ground + 1, z - 7, x + 1, ground + 1, z + 7, M.step);
    for (let angle = 0; angle <= 180; angle += 3) {
        const turn = (angle * Math.PI) / 180;
        const [dz, dy] = [Math.round(6 * Math.cos(turn)), Math.round(10 * Math.sin(turn))];
        grid.fill(x - 1, ground + 2 + dy, z + dz, x + 1, ground + 3 + dy, z + dz, dy > 8 ? M.keel : M.frame);
        for (let y = 0; y < dy; y++) {
            grid.setIfAir(x, ground + 2 + y, z + dz, M.gateGlow);
        }
    }
    for (const side of [-7, 7]) {
        grid.fill(x, ground + 2, z + side, x, ground + 4, z + side, M.wall);
        grid.set(x, ground + 5, z + side, M.lens);
    }
}

function buildTrainingYard(grid, { x, z, radius }) {
    const ground = LEVELS[2].ground;
    grid.disc(x, ground, z, radius, M.pavingWarm);
    grid.ring(x, ground, z, radius, M.wall);
    grid.ring(x, ground, z, 6, M.pavingDark);
    for (const [dx, dz] of [[-7, -5], [-8, 0], [-7, 5]]) {
        grid.fill(x + dx, ground + 1, z + dz, x + dx, ground + 2, z + dz, M.straw);
        grid.fill(x + dx, ground + 2, z + dz - 1, x + dx, ground + 2, z + dz + 1, M.straw);
        grid.set(x + dx, ground + 3, z + dz, M.keel);
    }
    for (const [dx, dz] of [[9, -7], [9, 7], [-9, -8], [-9, 8]]) {
        lampPost(grid, x + dx, ground, z + dz);
    }
}

function buildSkittleGarden(grid, { x, z, radius }) {
    const ground = LEVELS[2].ground;
    grid.disc(x, ground, z, radius, M.meadow);
    for (const lane of [-4, 0, 4]) {
        grid.fill(x - 8, ground, z + lane, x + 8, ground, z + lane + 1, M.deck);
        grid.fill(x - 7, ground + 1, z + lane, x - 7, ground + 2, z + lane + 1, M.ivory);
    }
    lampPost(grid, x + 8, ground, z - 6);
    lampPost(grid, x - 6, ground, z + 7);
}

/** A quiet pond for figures that did not come back. */
function buildLanternPond(grid, { x, z, radius }) {
    const ground = LEVELS[3].ground;
    grid.disc(x, ground, z, radius, M.meadow);
    grid.disc(x, ground, z, radius - 3, M.sand);
    grid.disc(x, ground, z, radius - 4, M.water);
    for (const [dx, dz] of [[-4, 1], [-2, -4], [1, 3], [3, -2], [0, -1], [-1, 5], [4, 2]]) {
        grid.set(x + dx, ground + 1, z + dz, M.lamp);
    }
    grid.fill(x - radius + 2, ground + 1, z - 1, x - radius + 2, ground + 9, z, M.trunk);
    crown(grid, x - radius + 3, ground + 11, z, 6, 4, M.leafGreen);
    for (const [dx, dz] of [[-6, -7], [2, -9], [7, 6], [-3, 9]]) {
        grid.fill(x + dx, ground + 1, z + dz, x + dx + 1, ground + 1, z + dz, M.bloomWhite);
        grid.setIfAir(x + dx, ground + 1, z + dz + 1, M.bloomPink);
    }
}

function buildBowsprit(grid, { x, z }) {
    const ground = LEVELS[3].ground;
    for (let step = 0; step <= 12; step++) {
        const half = Math.max(0, Math.round(4 * (1 - step / 13)));
        grid.fill(x + step, ground, z - half, x + step, ground, z + half, M.deck);
        for (const side of [-half, half]) {
            grid.fill(x + step, ground - 2, z + side, x + step, ground + 1, z + side, M.deckDark);
        }
    }
    grid.fill(x - 1, ground + 1, z - 3, x, ground + 1, z + 3, M.air);
    for (let step = 0; step <= 8; step++) {
        grid.set(x + 12 + step, ground + 2 + Math.floor(step / 2), z, M.keel);
    }
    grid.fill(x + 19, ground + 3, z, x + 19, ground + 4, z, M.lamp);
}

function buildWestGate(grid) {
    const ground = LEVELS[3].ground;
    const { x, z } = WEST_GATE;
    for (const side of [-6, 6]) {
        grid.fill(x - 3, ground, z + side - 2, x + 3, ground + 10, z + side + 2, M.wall);
        grid.fill(x - 4, ground + 11, z + side - 3, x + 4, ground + 11, z + side + 3, M.frame);
        for (let step = 0; step <= 3; step++) {
            grid.fill(x - 4 + step, ground + 12 + step, z + side - 3 + step, x + 4 - step, ground + 12 + step, z + side + 3 - step, M.roofOrange);
        }
        grid.set(x + 4, ground + 5, z + side, M.glow);
        grid.set(x - 4, ground + 5, z + side, M.glow);
    }
    grid.fill(x - 2, ground + 6, z - 4, x + 2, ground + 9, z + 4, M.plaster);
    grid.fill(x - 2, ground + 6, z - 4, x + 2, ground + 6, z + 4, M.frame);
    grid.fill(x - 3, ground + 10, z - 4, x + 3, ground + 10, z + 4, M.roofBrown);
    grid.fill(x - 2, ground + 11, z - 4, x + 2, ground + 11, z + 4, M.roofBrown);
    for (const window of [-2, 2]) {
        grid.fill(x + 2, ground + 7, z + window, x + 2, ground + 8, z + window, M.glow);
    }
}
