/** usage: build.js [--parts a,b] [--around PART | --box W,E,N,S] [--json OUT.json] [--world FOLDER] */
import { parseArgs } from "node:util";
import { checkTown } from "../src/checks/index.js";
import { writeBlockList } from "../src/export/block-list.js";
import { writeWorld } from "../src/export/anvil.js";
import { buildTown } from "../src/town.js";
import { areasOf } from "../src/zones.js";

const PICTURE_MARGIN = 14;

const { values } = parseArgs({ options: { parts: { type: "string" }, around: { type: "string" }, box: { type: "string" }, json: { type: "string" }, world: { type: "string" }, quiet: { type: "boolean" } } });

function wantedBox(bounds) {
    if (values.box) {
        const [west, east, north, south] = values.box.split(",").map(Number);
        return { west, east, north, south };
    }
    if (values.around) {
        const areas = areasOf(values.around);
        const reach = (side, pick, sign) => pick(...areas.map((area) => area[side])) + sign * PICTURE_MARGIN;
        return { west: reach("west", Math.min, -1), east: reach("east", Math.max, 1), north: reach("north", Math.min, -1), south: reach("south", Math.max, 1) };
    }
    return bounds;
}

const town = await buildTown(values.parts?.split(",") ?? null);
const { world } = town;
if (values.json) {
    writeBlockList(world, wantedBox(world.bounds), values.json);
}
if (values.world) {
    writeWorld(world, values.world);
}
if (!values.quiet) {
    const problems = checkTown(town);
    problems.forEach(({ rule, count, examples }) => console.log(`${rule}: ${count}  ${examples.join(" | ")}`));
    console.log(problems.length === 0 ? "no problems" : `${problems.length} rules broken`);
    process.exitCode = problems.length === 0 ? 0 : 1;
}
