import { writeFileSync } from "node:fs";
import { DIRECTIONS } from "../core/block-data.js";

const AROUND = Object.values(DIRECTIONS);

/** [[x, y, z, state], ...] of everything that can be seen, and one hidden layer behind it. */
export function writeBlockList(world, { west, east, north, south }, path) {
    const seen = (x, y, z) => AROUND.some(([dx, dy, dz]) => !world.at(x + dx, y + dy, z + dz).full || world.at(x + dx, y + dy, z + dz).name.endsWith("_leaves"));
    const rows = [];
    world.eachBlock(([x, y, z], state) => {
        if (x < west || x > east || z < north || z > south) {
            return;
        }
        if (seen(x, y, z) || AROUND.some(([dx, dy, dz]) => seen(x + dx, y + dy, z + dz))) {
            rows.push(JSON.stringify([x, y, z, state.text]));
        }
    });
    writeFileSync(path, `[${rows.join(",\n")}]`);
}
