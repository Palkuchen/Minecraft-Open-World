import { M } from "./materials.js";
import { HILL, LIGHTHOUSE } from "./plan.js";

const BAND_HEIGHT = 7;
const PLINTH = 4;
const LAMP_ROWS = 5;
const OPEN_LANDS = 1;
const WINDOW_EVERY = 6;

/** Ivory and terracotta bands, on top a glass room with one pane for each land. */
export function buildLighthouse(grid) {
    const { x, z, height, foot, top } = LIGHTHOUSE;
    const ground = HILL.ground;
    grid.disc(x, ground + 1, z, foot + 2, M.stone);
    for (let step = 1; step <= height; step++) {
        const radius = foot + ((top - foot) * step) / height;
        const band = Math.floor(step / BAND_HEIGHT) % 2 === 0 ? M.ivory : M.terracotta;
        const material = step <= PLINTH ? M.wall : step % BAND_HEIGHT === 0 ? M.step : band;
        grid.disc(x, ground + step, z, radius, material);
        if (step > PLINTH && step % WINDOW_EVERY < 2) {
            const reach = Math.round(radius);
            for (const [dx, dz] of [[reach, 0], [-reach, 0], [0, reach], [0, -reach]]) {
                grid.set(x + dx, ground + step, z + dz, M.glow);
            }
        }
    }
    grid.fill(x + 7, ground + 2, z - 1, x + 9, ground + 4, z + 1, M.air);
    grid.fill(x + 6, ground + 2, z - 1, x + 6, ground + 4, z + 1, M.door);
    buildLantern(grid, x, ground + height, z);
}

function buildLantern(grid, x, floor, z) {
    grid.disc(x, floor - 1, z, 6.2, M.frameDark);
    grid.disc(x, floor, z, 7.6, M.deck);
    grid.ring(x, floor + 1, z, 7.6, M.frameDark);
    for (let row = 1; row <= LAMP_ROWS; row++) {
        grid.disc(x, floor + row, z, 1.5, M.lens);
        grid.ring(x, floor + row, z, 4.3, row <= OPEN_LANDS ? M.lens : M.lensOff);
        for (const [dx, dz] of [[3, 3], [3, -3], [-3, 3], [-3, -3]]) {
            grid.set(x + dx, floor + row, z + dz, M.copper);
        }
    }
    [5.4, 4.6, 3.6, 2.4, 1.2].forEach((radius, step) => grid.disc(x, floor + LAMP_ROWS + 1 + step, z, radius, M.copper));
    grid.fill(x, floor + LAMP_ROWS + 6, z, x, floor + LAMP_ROWS + 9, z, M.iron);
}
