import { buildHullRoof } from "../../kit/hull-roof.js";
import { fullBlock } from "../../kit/styles.js";
import { pick } from "../../kit/walls.js";
import { INN } from "./inn-plan.js";
import { buildCrossGable, growToRoof, setRibs } from "./roof-tools.js";

const { half, back, middle, eaves, partition, roofLimit, upper } = INN;
const HALF_WIDTH = 7;
const GABLE = { x: 0, y: 9, face: 1, half: 7, reach: 7 };
const DORMERS = [-9, 9];
const DORMER = { y: 13, half: 2, reach: 6 };
const RIBS = [-5, -2, 2, 5];
const SEED = 41;

export function buildInnRoof(frame, style) {
    buildHullRoof(frame, { z: middle, y: eaves, halfLength: half, halfWidth: HALF_WIDTH, style, ends: 2, ribs: false });
    const inside = [];
    for (let z = back; z <= 0; z++) {
        inside.push([-half, z], [half, z]);
    }
    growToRoof(frame, inside, eaves + 1, roofLimit, (x, y, z) => pick(style.wall, z, y, SEED));
    buildCrossGable(frame, { ...GABLE, style, seed: SEED, open: true });
    setRibs(frame, RIBS, { middle, halfWidth: HALF_WIDTH, from: eaves, limit: roofLimit, wood: style.frame });
    closeRooms(frame, style);
    for (const x of DORMERS) {
        buildDormer(frame, x, style);
        buildDormer(frame.facing("north", [0, 0, back]), x, style);
    }
    buildChimney(frame);
}

/** The hall reaches up to the keel, the guest rooms have a ceiling. The space above them stays closed. */
function closeRooms(frame, style) {
    for (const side of [-1, 1]) {
        const wall = [];
        for (let z = back + 1; z < 0; z++) {
            wall.push([side * partition, z]);
        }
        const isPost = (z) => z === back + 1 || z === middle || z === -1;
        growToRoof(frame, wall, upper + 1, roofLimit, (x, y, z) => (y === eaves ? `${style.frame}[axis=z]` : isPost(z) ? `${style.frame}[axis=y]` : pick(style.wall, z, y, SEED + 1)));
        frame.fill([side * (partition + 1), eaves, back + 1], [side * (half - 1), eaves, -1], (x, y, z) => (z % 3 === -1 ? `${style.frame}[axis=x]` : fullBlock("spruce")));
    }
}

function buildDormer(frame, x, style) {
    const face = 2;
    const { y } = DORMER;
    for (const side of [-1, 1]) {
        frame.fill([x + side, y - 2, face], [x + side, y, face], "stripped_spruce_log[axis=y]");
        frame.fill([x + side, y - 2, 1], [x + side, y, 0], "smooth_sandstone");
        frame.set(x + side, y - 3, face, `${style.wood}_stairs[facing=north,half=top]`);
    }
    buildCrossGable(frame, { x, face, ...DORMER, style, seed: SEED + 2 });
    frame.set(x, y - 3, face, `${style.wood}_stairs[facing=north,half=top]`);
    frame.set(x, y - 2, face, fullBlock(style.wood));
    frame.fill([x, y - 1, face], [x, y, face], "glass_pane");
    frame.fill([x, y - 1, face - 1], [x, y, face - 1], "ochre_froglight");
}

/** Rises from the hearth in the south, wide enough to shelter the fire that smokes on top. */
function buildChimney(frame) {
    const [x, z] = [-10, -10];
    const top = 21;
    const brick = (px, y, pz) => pick(["bricks", "bricks", "bricks", "granite"], px + pz * 5, y, SEED);
    frame.fill([x - 1, eaves + 1, z - 1], [x + 1, top - 2, z + 1], brick);
    for (let dx = -1; dx <= 1; dx++) {
        for (let dz = -1; dz <= 1; dz++) {
            if (dx || dz) {
                const facing = dx === 0 ? (dz > 0 ? "north" : "south") : dx > 0 ? "west" : "east";
                frame.set(x + dx, top - 1, z + dz, `brick_stairs[facing=${facing},half=top]`);
                frame.set(x + dx, top, z + dz, dx && dz ? "brick_wall" : "brick_slab");
            }
        }
    }
    frame.set(x, top - 1, z, "bricks");
    frame.set(x, top, z, "campfire[lit=true]");
}
