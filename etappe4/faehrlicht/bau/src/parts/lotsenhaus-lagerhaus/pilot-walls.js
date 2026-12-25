import { buildTimberWall } from "../gasthaus-garkueche/timber-wall.js";
import { PILOT } from "./pilot-plan.js";

const { half, back, middle, upper, eaves } = PILOT;
const DEEP = 7;
const SEED = 57;
const window = (from, to, bottom, top) => ({ from, to, bottom, top });

/** The filling has windows wherever a room lies behind it. The chart chamber is the only blind stretch. */
export function buildPilotWalls(frame, style) {
    const lower = { base: 0, height: upper, style, plinth: true };
    const top = { base: upper, height: eaves - upper, style };
    const south = frame.facing("west", [-half, 0, middle]);
    const north = frame.facing("east", [half, 0, middle]);
    const rear = frame.facing("north", [0, 0, back]);
    buildTimberWall(south, { ...lower, half: DEEP, posts: [-DEEP, -4, 0, 4, DEEP], windows: [window(-3, -1), window(1, 3)], seed: SEED });
    buildTimberWall(south, { ...top, half: DEEP, posts: [-DEEP, DEEP], seed: SEED + 1 });
    buildTimberWall(north, { ...lower, half: DEEP, posts: [-DEEP, 0, DEEP], windows: [window(-5, -3), window(2, 4)], seed: SEED + 2 });
    buildTimberWall(north, { ...top, half: DEEP, posts: [-DEEP, -1, 3, DEEP], windows: [window(-5, -3, 2, 3), window(0, 1)], seed: SEED + 3 });
    buildTimberWall(rear, { ...lower, half, posts: [-half, -3, 3, half], windows: [window(0, 1, 2, 2), window(7, 8)], seed: SEED + 4 });
    buildTimberWall(rear, { ...top, half, posts: [-half, -2, 5, half], windows: [window(1, 2), window(7, 8)], seed: SEED + 5 });
    buildTimberWall(frame, { ...lower, half, posts: [-7, -2, 2, half], windows: [window(-5, -4), window(4, 8)], seed: SEED + 6 });
    buildTimberWall(frame, { ...top, half, posts: [-7, -3, 3, half], windows: [window(-5, -5, 3, 4), window(4, 8, 1, 3)], seed: SEED + 7 });
    for (const [side, reach] of [[frame, half], [rear, half], [south, DEEP], [north, DEEP]]) {
        side.fill([-reach, eaves, 0], [reach, eaves, 0], `${style.frame}[axis=x]`);
    }
}
