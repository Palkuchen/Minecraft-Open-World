import { INN } from "./inn-plan.js";
import { buildTimberWall } from "./timber-wall.js";

const { half, back, middle, upper, eaves } = INN;
const DEEP = 7;
const SEED = 11;
const window = (from, to, bottom, top) => ({ from, to, bottom, top });

export function buildInnWalls(frame, style) {
    const lower = { base: 0, height: upper, style, plinth: true };
    const top = { base: upper, height: eaves - upper, style };
    const south = frame.facing("west", [-half, 0, middle]);
    const north = frame.facing("east", [half, 0, middle]);
    const rear = frame.facing("north", [0, 0, back]);
    const corners = [-DEEP, 0, DEEP];
    buildTimberWall(south, { ...lower, half: DEEP, posts: corners, windows: [window(3, 4)], seed: SEED });
    buildTimberWall(south, { ...top, half: DEEP, posts: corners, windows: [window(3, 4)], seed: SEED + 1 });
    buildTimberWall(north, { ...lower, half: DEEP, posts: corners, windows: [window(-4, -3)], seed: SEED + 2 });
    buildTimberWall(north, { ...top, half: DEEP, posts: corners, windows: [window(-4, -3), window(3, 4)], seed: SEED + 3 });
    buildTimberWall(rear, { ...lower, half, posts: [-half, -6, 1, 5, half], windows: [window(-10, -9), window(8, 9)], seed: SEED + 4 });
    buildTimberWall(rear, { ...top, half, posts: [-half, -7, 0, 7, half], windows: [window(-10, -9), window(-4, -2, 2, 3), window(3, 5, 2, 3), window(9, 10)], seed: SEED + 5 });
    buildTimberWall(frame, { ...lower, half, recess: 1, posts: [-half, -7, -2, 2, 7, half], windows: [window(-10, -9), window(-5, -4), window(4, 5), window(9, 10)], seed: SEED + 6 });
    buildTimberWall(frame, { ...top, half, posts: [-half, -7, -4, 4, 7, half], seed: SEED + 7 });
    for (const side of [frame, south, north, rear]) {
        const reach = side === frame || side === rear ? half : DEEP;
        side.fill([-reach, eaves, 0], [reach, eaves, 0], `${style.frame}[axis=x]`);
    }
}
