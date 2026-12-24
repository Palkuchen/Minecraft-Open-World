import { BOUNDS } from "../../entwurf/src/plan.js";
import { buildShell } from "./base/shell.js";
import { BlockData } from "./core/block-data.js";
import { Canvas, LifeCanvas } from "./core/canvas.js";
import { finish } from "./core/finish.js";
import { World } from "./core/world.js";
import { PARTS } from "./parts/index.js";
import { LIFE, ownerAt } from "./zones.js";

/** Builds the shell and then the wanted parts in their fixed order. Without a list, all of them. */
export async function buildTown(wanted = null) {
    const world = new World(BOUNDS, new BlockData());
    buildShell(world);
    const dropped = {};
    const visits = [];
    for (const [name, load] of Object.entries(PARTS)) {
        if (wanted && !wanted.includes(name)) {
            continue;
        }
        const canvas = name === LIFE ? new LifeCanvas(world, name, ownerAt) : new Canvas(world, name, ownerAt);
        visits.push(...((await load()).build(canvas) ?? []));
        dropped[name] = canvas.dropped;
    }
    finish(world);
    return { world, dropped, visits };
}
