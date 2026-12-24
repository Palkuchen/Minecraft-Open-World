import { pick } from "../../kit/walls.js";

const PLINTH = ["stone_bricks", "stone_bricks", "cobblestone", "andesite", "stone_bricks"];
const POTS = ["potted_fern", "potted_oxeye_daisy", "potted_cornflower", "potted_flowering_azalea_bush", "potted_azure_bluet", "potted_allium"];

/**
 * One storey of a wall, seen from outside with its outer face at z = 0. `posts` are columns, `windows` are
 * `{ from, to, bottom, top }` measured from `base`. With `recess` the filling stands one block behind the posts.
 */
export function buildTimberWall(frame, { half, base, height, style, posts, windows = [], recess = 0, plinth = false, seed = 0 }) {
    for (let x = -half; x <= half; x++) {
        for (let y = 1; y < height; y++) {
            const stone = plinth && y === 1;
            frame.set(x, base + y, -recess, stone ? pick(PLINTH, x, y, seed) : pick(style.wall, x, y, seed));
            if (recess) {
                frame.set(x, base + y, 0, stone ? pick(PLINTH, x, y, seed + 1) : "air");
            }
        }
    }
    for (let depth = 0; depth <= recess; depth++) {
        frame.fill([-half, base + height, -depth], [half, base + height, -depth], `${style.frame}[axis=x]`);
        posts.forEach((x) => frame.fill([x, base + 1, -depth], [x, base + height - 1, -depth], `${style.frame}[axis=y]`));
    }
    windows.forEach((window) => buildWindow(frame, window, { base, style, face: 1 - recess, ledge: recess > 0, posts, seed }));
}

/** Panes in the wall, a board or the plinth below with one or two plants, and open shutters at both sides. */
function buildWindow(frame, { from, to, bottom = 2, top = 3 }, { base, style, face, ledge, posts, seed }) {
    frame.fill([from, base + bottom, face - 1], [to, base + top, face - 1], "glass_pane");
    for (let x = from; x <= to; x++) {
        if (!ledge) {
            frame.setIfAir(x, base + bottom - 1, face, `${style.wood}_trapdoor[facing=south,half=top]`);
        }
        if ((x - from) % 3 !== 1) {
            frame.setIfAir(x, base + bottom, face, pick(POTS, x, base, seed));
        }
    }
    for (const x of [from - 1, to + 1]) {
        if (posts.includes(x)) {
            continue;
        }
        for (let y = bottom; y <= top; y++) {
            frame.setIfAir(x, base + y, face, `${style.wood}_trapdoor[facing=south,half=${y === top ? "top" : "bottom"},open=true]`);
        }
    }
}
