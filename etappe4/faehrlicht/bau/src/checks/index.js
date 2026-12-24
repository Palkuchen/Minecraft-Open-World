import { checkBlocks } from "./blocks.js";
import { checkFloating } from "./floating.js";
import { checkSupport } from "./support.js";
import { checkWays } from "./ways.js";
import { checkWater } from "./water.js";

const SHOWN = 4;

/** Runs every rule over the whole town, so that seams between parts are always included. */
export function checkTown({ world, dropped, visits }) {
    const found = [
        ...Object.entries(dropped).map(([name, cells]) => [`${name} builds outside its area`, cells.map(([x, y, z, state]) => [[x, y, z], state])]),
        ...checkBlocks(world),
        ...checkSupport(world),
        ...checkFloating(world),
        ...checkWater(world),
        ...checkWays(world, visits),
    ];
    return found.filter(([, cells]) => cells.length > 0).map(([rule, cells]) => ({ rule, count: cells.length, examples: cells.slice(0, SHOWN).map(([place, note]) => `${place} ${note ?? ""}`) }));
}
