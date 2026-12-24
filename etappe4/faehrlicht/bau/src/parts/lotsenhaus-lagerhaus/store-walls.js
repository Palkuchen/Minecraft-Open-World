import { buildTimberWall } from "../gasthaus-garkueche/timber-wall.js";
import { STORE } from "./store-plan.js";

const { half, back, middle, upper, eaves } = STORE;
const DEEP = 7;
const SEED = 91;
const BOARDS = "stripped_oak_log[axis=y]";
const BARS = "iron_bars";
const window = (from, to, bottom, top) => ({ from, to, bottom, top });

/** Masonry with barred openings below, boards between dark posts above. */
export function buildStoreWalls(frame, style) {
    const boards = { ...style, wall: [BOARDS] };
    const lower = { base: 0, height: upper, style, plinth: true };
    const top = { base: upper, height: eaves - upper, style: boards };
    const south = frame.facing("west", [-half, 0, middle]);
    const north = frame.facing("east", [half, 0, middle]);
    const rear = frame.facing("north", [0, 0, back]);
    buildTimberWall(south, { ...lower, half: DEEP, posts: [-DEEP, -2, 2, DEEP], seed: SEED });
    buildTimberWall(south, { ...top, half: DEEP, posts: [-DEEP, -2, 2, DEEP], windows: [window(-1, 1)], seed: SEED + 1 });
    buildTimberWall(north, { ...lower, half: DEEP, posts: [-DEEP, DEEP], windows: [window(4, 5)], seed: SEED + 2 });
    buildTimberWall(north, { ...top, half: DEEP, posts: [-DEEP, -2, 2, DEEP], windows: [window(-5, -4), window(4, 5)], seed: SEED + 3 });
    buildTimberWall(rear, { ...lower, half, posts: [-half, -4, 0, 4, half], windows: [window(-7, -6)], seed: SEED + 4 });
    buildTimberWall(rear, { ...top, half, posts: [-half, -4, 0, 4, half], windows: [window(-7, -6), window(6, 7)], seed: SEED + 5 });
    buildTimberWall(frame, { ...lower, half, posts: [-half, -4, 4, half], windows: [], seed: SEED + 6 });
    buildTimberWall(frame, { ...top, half, posts: [-half, -5, 5, half], windows: [window(-7, -7), window(7, 7, 3, 4)], seed: SEED + 7 });
    bar(south, [[-5, -4], [0, 0], [4, 5]]);
    bar(north, [[-5, -4]]);
    bar(rear, [[-2, -2], [2, 2]]);
    bar(frame, [[-7, -6], [6, 7]]);
    for (const [side, reach] of [[frame, half], [rear, half], [south, DEEP], [north, DEEP]]) {
        side.fill([-reach, eaves, 0], [reach, eaves, 0], `${style.frame}[axis=x]`);
        buttress(side, side === north ? [-DEEP, -4, 3, DEEP] : side === south ? [-reach, reach] : []);
    }
}

/** High slits under a lintel, too narrow for a thief. */
function bar(wall, spans) {
    for (const [from, to] of spans) {
        for (let x = from; x <= to; x++) {
            wall.set(x, 3, 0, BARS);
            wall.setIfAir(x, 2, 1, "stone_brick_stairs[facing=north,half=top]");
        }
    }
}

function buttress(wall, places) {
    for (const x of places) {
        wall.fill([x, 1, 1], [x, 2, 1], "stone_bricks");
        wall.set(x, 3, 1, "stone_brick_stairs[facing=north]");
    }
}
