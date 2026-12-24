import { chance } from "../../../entwurf/src/noise.js";

export const FLOOR_HEIGHT = 4;
const PLINTH = ["stone_bricks", "stone_bricks", "cobblestone", "mossy_stone_bricks", "andesite"];
const POTS = ["potted_fern", "potted_oxeye_daisy", "potted_allium", "potted_azure_bluet", "potted_flowering_azalea_bush", "potted_cornflower"];

export const pick = (list, ...place) => list[Math.floor(chance(place[0] + (place[1] ?? 0) * 31, place[2] ?? 0, 95) * list.length)];

/** Positions of the posts: the corners, the door posts and one post for every long stretch between them. */
function postsOf(half, door) {
    const fixed = door ? [-half, -1, 1, half] : [-half, half];
    const posts = new Set(fixed);
    fixed.slice(1).forEach((right, index) => {
        const left = fixed[index];
        const bays = Math.max(1, Math.round((right - left) / 4));
        for (let bay = 1; bay < bays && !(door && left === -1); bay++) {
            posts.add(left + Math.round(((right - left) * bay) / bays));
        }
    });
    return [...posts].sort((a, b) => a - b);
}

/**
 * One side of a house, seen from outside, with its middle at x = 0 and its outer face at z = 0.
 * On the ground floor the filling may stand one block back, so that posts and beam throw a shadow.
 */
export function buildWall(frame, { half, floors, style, door = false, recessed = false, windows = true, seed = 0 }) {
    for (let floor = 0; floor < floors; floor++) {
        const base = floor * FLOOR_HEIGHT;
        const plane = recessed && floor === 0 ? -1 : 0;
        const posts = postsOf(half, door && floor === 0);
        fillWall(frame, { half, base, plane, floor, style, seed });
        posts.forEach((x) => frame.fill([x, base + 1, 0], [x, base + FLOOR_HEIGHT - 1, 0], `${style.frame}[axis=y]`));
        for (const z of plane === 0 ? [0] : [0, plane]) {
            frame.fill([-half, base + FLOOR_HEIGHT, z], [half, base + FLOOR_HEIGHT, z], `${style.frame}[axis=x]`);
        }
        posts.slice(1).forEach((right, index) => {
            const left = posts[index];
            const isDoor = door && floor === 0 && left === -1;
            if (isDoor) {
                buildDoor(frame, plane, style);
            } else if (windows && right - left > 2) {
                buildWindow(frame, { left, right, base, plane, style, seed: seed + floor * 7 + index });
            }
        });
    }
}

function fillWall(frame, { half, base, plane, floor, style, seed }) {
    for (let x = -half; x <= half; x++) {
        for (let y = base + 1; y < base + FLOOR_HEIGHT; y++) {
            const plinth = floor === 0 && y === 1;
            frame.set(x, y, plane, plinth ? pick(PLINTH, x, y, seed) : pick(style.wall, x, y, seed));
            if (plane < 0) {
                frame.set(x, y, 0, plinth ? pick(PLINTH, x, y, seed + 1) : "air");
            }
        }
    }
}

function buildDoor(frame, plane, { wood }) {
    frame.fill([0, 1, plane], [0, 2, 0], "air");
    frame.set(0, 0, 0, "stone_bricks");
    frame.set(0, 1, plane, `${wood}_door[facing=north,half=lower]`);
    frame.set(0, 2, plane, `${wood}_door[facing=north,half=upper]`);
    frame.set(0, 3, 0, `${wood}_stairs[facing=north,half=top]`);
    frame.set(0, 3, plane, `${wood}_planks`);
    frame.setIfAir(1, 3, 1, `${wood}_fence`);
    frame.setIfAir(1, 2, 1, "lantern[hanging=true]");
}

/** Glass in the wall, a board with a plant below and shutters beside it. */
function buildWindow(frame, { left, right, base, plane, style, seed }) {
    const middle = (left + right) / 2;
    const from = Math.floor(middle);
    const to = right - left > 4 ? Math.ceil(middle) : from;
    for (let x = from; x <= to; x++) {
        frame.fill([x, base + 2, plane], [x, base + 3, plane], "glass_pane");
    }
    const outside = plane + 1;
    const hasBench = plane < 0;
    if (!hasBench) {
        for (let x = from; x <= to; x++) {
            frame.setIfAir(x, base + 1, outside, `${style.wood}_trapdoor[facing=south,half=top]`);
        }
    }
    if (chance(seed, from, 96) < 0.6) {
        frame.setIfAir(from, base + 2, outside, pick(POTS, from, base, seed));
    }
    for (const x of [from - 1, to + 1]) {
        if (x > left && x < right) {
            for (const [y, half] of [[base + 2, "bottom"], [base + 3, "top"]]) {
                frame.setIfAir(x, y, outside, `${style.wood}_trapdoor[facing=south,half=${half},open=true]`);
            }
        }
    }
}
