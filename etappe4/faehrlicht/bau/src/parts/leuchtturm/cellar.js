import { chance } from "../../../../entwurf/src/noise.js";
import { disc, isRoom, rim } from "./shape.js";
import { FLIGHTS, HOLE, directions } from "./stairs.js";

const FLOOR = -6;
const WALL_RADIUS = 6.5;
const isInside = isRoom(0);
const GLASS = ["gray_stained_glass", "light_blue_stained_glass", "cyan_stained_glass", "light_gray_stained_glass", "blue_stained_glass"];
const ON_STAIR = new Set(FLIGHTS[0].map(String));
const LAMPS = [[-3, -2], [0, -3], [3, -2], [-3, 2], [0, 2], [3, 1]];
const POST_EVERY = 3;
/** The shelf that hides the way down. */
const SCREEN = [[0, 3], [1, 3], [2, 3]];

/** The lens chamber lies under the entrance. Its stair runs below the first flight and starts behind a shelf. */
export function buildCellar(frame) {
    for (const [x, z] of disc(WALL_RADIUS)) {
        frame.set(x, FLOOR, z, isInside(x, z) ? ((x + z) % 2 === 0 ? "polished_tuff" : "tuff_bricks") : "stone_bricks");
        for (let y = FLOOR + 1; y < 0; y++) {
            frame.set(x, y, z, isInside(x, z) ? (y === -1 && !ON_STAIR.has(String([x, z])) ? "dark_oak_planks" : "air") : y === FLOOR + 1 || y === -1 ? "tuff_bricks" : "stone_bricks");
        }
    }
    layWayDown(frame);
    buildScreen(frame);
    fillRacks(frame);
    buildBench(frame);
    return [{ name: "lens chamber", at: [0, FLOOR + 1, 1] }, { name: "behind the shelf", at: [0, 1, 4] }];
}

/** Step by step under the flight above, so the head always has the same room. */
function layWayDown(frame) {
    const path = FLIGHTS[0];
    const facing = directions(path);
    for (let index = 1; index < path.length - 1; index++) {
        const [x, z] = path[index];
        const y = FLOOR + index;
        frame.fill([x, FLOOR + 1, z], [x, y, z], "stone_bricks");
        frame.set(x, y, z, `stone_brick_stairs[facing=${facing[index]}]`);
        if (index >= path.length - 1 - HOLE) {
            frame.fill([x, 0, z], [x, 2, z], "air");
        }
    }
    for (const [x, z] of [[1, 5], [0, 5], [-1, 5], [5, 1]]) {
        frame.fill([x, FLOOR + 1, z], [x, -1, z], "stone_bricks");
    }
}

function buildScreen(frame) {
    SCREEN.forEach(([x, z], index) => {
        frame.set(x, 1, z, index === 1 ? "barrel[facing=north]" : "spruce_planks");
        frame.fill([x, 2, z], [x, 3, z], "bookshelf");
        frame.set(x, 4, z, "spruce_slab");
    });
    const [x, z] = FLIGHTS[0][2];
    frame.set(x, 1, z, "barrel[facing=north]");
}

/** Stacks between dark posts, one pane on the other, for the lands that are still closed. */
function fillRacks(frame) {
    const places = rim(WALL_RADIUS - 1).filter(([x, z]) => isInside(x, z) && (x < 0 || z < 0) && x !== 0 && z !== 0);
    places.sort((a, b) => Math.atan2(a[1], a[0]) - Math.atan2(b[1], b[0]));
    for (const [index, [x, z]] of places.entries()) {
        if (index % POST_EVERY === 0) {
            frame.fill([x, FLOOR + 1, z], [x, -2, z], "stripped_dark_oak_log[axis=y]");
            continue;
        }
        frame.fill([x, FLOOR + 1, z], [x, -2, z], (_, y) => GLASS[Math.floor(chance(x + y * 7, z, 74) * GLASS.length)]);
    }
}

/** Here the glass is ground. The one pane that already burns shows what the others wait for. */
function buildBench(frame) {
    const table = FLOOR + 1;
    frame.fill([-1, table, -1], [1, table, 0], "stripped_dark_oak_log[axis=x]");
    frame.set(-1, table + 1, -1, "grindstone[face=floor,facing=north]");
    frame.set(1, table + 1, -1, "candle[candles=4,lit=true]");
    frame.set(0, table + 1, 0, "light_gray_stained_glass");
    frame.fill([-5, table, 0], [-5, table + 1, 0], "waxed_oxidized_chiseled_copper");
    frame.set(-5, table + 2, 0, "shroomlight");
    for (const [x, z] of LAMPS) {
        frame.set(x, -2, z, "lantern[hanging=true]");
    }
}
