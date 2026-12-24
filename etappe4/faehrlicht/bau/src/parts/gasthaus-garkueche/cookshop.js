import { buildHullRoof } from "../../kit/hull-roof.js";
import { houseFrame } from "../../kit/house.js";
import { STYLES } from "../../kit/styles.js";
import { pick } from "../../kit/walls.js";
import { buildCookshopFront } from "./cookshop-front.js";
import { furnishCookshop } from "./cookshop-room.js";
import { buildCookshopYard } from "./cookshop-yard.js";
import { growToRoof, setRibs } from "./roof-tools.js";
import { buildTimberWall } from "./timber-wall.js";

const HALF = 6;
const BACK = -12;
const MIDDLE = -6;
const HEIGHT = 4;
const EAVES = 5;
const ROOF_LIMIT = 14;
const SEED = 23;
/** Warm white in one tone, so that the orange roof stands out. */
const PLASTER = "mushroom_stem";

export function buildCookshop(canvas, house) {
    const { frame } = houseFrame(canvas, house);
    const style = { ...STYLES[house.style], wall: [PLASTER] };
    frame.fill([-HALF, -2, BACK], [HALF, -1, 0], "stone");
    frame.fill([-HALF, 0, BACK], [HALF, 0, 0], (x, y, z) => ((x + z) % 2 === 0 ? "polished_tuff" : "tuff_bricks"));
    frame.fill([-HALF, 1, BACK], [HALF, EAVES + 10, 0], "air");
    buildWalls(frame, style);
    buildRoof(frame, style);
    buildCookshopFront(frame, style);
    const visits = [...furnishCookshop(frame, style), ...buildCookshopYard(frame, style)];
    return visits.map(({ name, at }) => ({ name: `cookshop, ${name}`, at: frame.toWorld(...at) }));
}

function buildWalls(frame, style) {
    const wall = { half: HALF, base: 0, height: HEIGHT, style, plinth: true };
    const south = frame.facing("west", [-HALF, 0, MIDDLE]);
    const north = frame.facing("east", [HALF, 0, MIDDLE]);
    const rear = frame.facing("north", [0, 0, BACK]);
    const posts = [-HALF, -2, 2, HALF];
    buildTimberWall(south, { ...wall, posts, windows: [{ from: 0, to: 0 }, { from: 4, to: 4 }], seed: SEED });
    buildTimberWall(north, { ...wall, posts, windows: [{ from: -4, to: -4 }, { from: 0, to: 0 }], seed: SEED + 1 });
    buildTimberWall(rear, { ...wall, posts: [-HALF, -3, 3, HALF], windows: [{ from: 4, to: 5 }], seed: SEED + 2 });
    buildTimberWall(frame, { ...wall, posts, seed: SEED + 3 });
    for (const side of [frame, south, north, rear]) {
        side.fill([-HALF, EAVES, 0], [HALF, EAVES, 0], `${style.frame}[axis=x]`);
    }
}

function buildRoof(frame, style) {
    buildHullRoof(frame, { z: MIDDLE, y: EAVES, halfLength: HALF, halfWidth: HALF, style, ends: 2, ribs: false });
    const ends = [];
    for (let z = BACK; z <= 0; z++) {
        ends.push([-HALF, z], [HALF, z]);
    }
    growToRoof(frame, ends, EAVES + 1, ROOF_LIMIT, (x, y, z) => pick(style.wall, z, y, SEED + 4));
    setRibs(frame, [-4, 0, 4], { middle: MIDDLE, halfWidth: HALF, from: EAVES, limit: ROOF_LIMIT, wood: style.frame });
}
