/** Writes the town from above as a PPM picture. usage: map.js OUT.ppm */
import { writeFileSync } from "node:fs";
import { MATERIALS } from "../src/materials.js";
import { SEA_LEVEL } from "../src/plan.js";
import { buildTown } from "../src/town.js";

const SCALE = 4;
const SHADE = 0.13;
const MAX_STEPS = 3;

const { grid } = buildTown();
const { west, north, top, bottom } = grid.bounds;

function highest(x, z) {
    for (let y = top; y > bottom; y--) {
        const material = grid.get(x, y, z);
        if (material !== 0) {
            return { y, material };
        }
    }
    return { y: bottom, material: 0 };
}

const [width, height] = [grid.width * SCALE, grid.depth * SCALE];
const pixels = Buffer.alloc(width * height * 3);
for (let row = 0; row < grid.depth; row++) {
    for (let column = 0; column < grid.width; column++) {
        const { y, material } = highest(column + west, row + north);
        const beside = highest(column + west - 1, row + north).y;
        const steps = Math.max(-MAX_STEPS, Math.min(MAX_STEPS, y - beside));
        const light = y <= SEA_LEVEL ? 1 : 1 + steps * SHADE;
        const color = [1, 3, 5].map((start) => Math.min(255, Math.round(parseInt(MATERIALS[material].color.slice(start, start + 2), 16) * light)));
        for (let dy = 0; dy < SCALE; dy++) {
            for (let dx = 0; dx < SCALE; dx++) {
                pixels.set(color, ((row * SCALE + dy) * width + column * SCALE + dx) * 3);
            }
        }
    }
}
writeFileSync(process.argv[2], Buffer.concat([Buffer.from(`P6\n${width} ${height}\n255\n`), pixels]));
