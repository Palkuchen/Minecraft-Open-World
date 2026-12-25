import { fullBlock } from "../../kit/styles.js";
import { layBarrels, layBoatWork, layFirewood, layRopes, setBench, setWorkbench } from "./goods.js";

const roofOf = ({ home, style }) => (home.roof === "hull" ? style.roof : style.tiles);
const GOODS = { barrels: layBarrels, boat: layBoatWork, firewood: layFirewood, ropes: layRopes, seat: setBench, workbench: setWorkbench };

/**
 * A lean-to under the eaves: a low roof on posts from `from` to `to` along one side of the house. What stands
 * below is chosen by `goods`.
 */
export function buildLeanTo(h, { side = "right", from = -3, to = 3, goods, screen = null }) {
    const { style } = h;
    const { wall } = h.sides[side];
    const roof = roofOf(h);
    for (let x = from - 1; x <= to + 1; x++) {
        const isRim = x < from || x > to;
        const wood = isRim ? style.wood : roof;
        wall.fill([x, 1, 1], [x, 4, 3], "air");
        wall.set(x, 4, 1, `${wood}_stairs[facing=north]`);
        wall.set(x, 3, 2, `${wood}_slab[type=top]`);
        wall.set(x, 3, 3, `${wood}_slab`);
        if (!isRim) {
            wall.set(x, 3, 1, `${style.wood}_trapdoor[facing=south,half=top]`);
        }
    }
    for (const x of [from, to]) {
        wall.fill([x, 1, 3], [x, 2, 3], `${style.wood}_fence`);
        wall.set(x, 3, 1, `${style.frame}[axis=z]`);
    }
    if (screen) {
        wall.fill([screen === "left" ? from : to, 1, 1], [screen === "left" ? from : to, 2, 2], fullBlock(style.wood));
    }
    GOODS[goods](h, wall, { from, to });
}

/** A small gable over the front door on two posts. */
export function buildPorch(h, { depth = 3, posts = true }) {
    const { frame, style } = h;
    const roof = roofOf(h);
    for (let across = -2; across <= 2; across++) {
        const y = 5 - Math.abs(across);
        for (let z = 1; z <= depth; z++) {
            const wood = z === depth ? style.wood : roof;
            const state = across === 0 ? fullBlock(wood) : `${wood}_stairs[facing=${across < 0 ? "east" : "west"}]`;
            if (z > 1 || y < 5) {
                frame.set(across, y, z, state);
            }
            if (Math.abs(across) < 2 && z === depth) {
                frame.set(across, y - 1, z, across === 0 ? `${style.frame}[axis=z]` : `${style.wood}_stairs[facing=${across < 0 ? "west" : "east"},half=top]`);
            }
        }
    }
    frame.fill([1, 1, 1], [1, 3, 1], "air");
    frame.set(0, 4, 1, `${style.frame}[axis=z]`);
    frame.set(0, 4, 2, `${style.frame}[axis=z]`);
    frame.set(0, 3, 2, "lantern[hanging=true]");
    for (const x of [-2, 2]) {
        if (posts) {
            frame.fill([x, 1, depth], [x, 2, depth], `${style.wood}_fence`);
            frame.set(x, 3, depth, `${style.frame}[axis=y]`);
            frame.set(x, 1, 1, "barrel[facing=up]");
            frame.set(x, 2, 1, x < 0 ? "potted_fern" : "potted_oxeye_daisy");
        } else {
            frame.set(x, 2, 1, `${style.wood}_stairs[facing=north,half=top]`);
        }
    }
}

/** A roof along the front, resting on posts, with a bench on one side and barrels on the other. */
export function buildVeranda(h, { to = h.half }) {
    const { frame, half, style } = h;
    const roof = roofOf(h);
    for (let x = -half - 1; x <= to + 1; x++) {
        const wood = x < -half || x > to ? style.wood : roof;
        frame.set(x, 4, 1, `${wood}_slab[type=top]`);
        frame.set(x, 4, 2, `${wood}_slab`);
        frame.set(x, 3, 3, `${wood}_slab[type=top]`);
    }
    for (const x of new Set([-half, -2, Math.min(2, to), to])) {
        frame.fill([x, 1, 3], [x, 2, 3], `${style.wood}_fence`);
        frame.set(x, 3, 3, `${style.frame}[axis=y]`);
    }
    for (let x = 3; x < half; x++) {
        frame.set(-x, 1, 3, `${style.wood}_fence`);
        frame.set(-x, 1, 1, "spruce_stairs[facing=north]");
        if (x < to) {
            frame.set(x, 1, 3, `${style.wood}_fence`);
        }
    }
    frame.set(half - 1, 1, 1, "barrel[facing=up]");
    frame.set(half - 1, 2, 1, "potted_flowering_azalea_bush");
    frame.set(3, 1, 1, "barrel[facing=south]");
    if (to > 3) {
        frame.fill([1, 1, 1], [1, 3, 1], "air");
    }
    for (const x of to > 3 ? [-3, 3] : [-3]) {
        frame.set(x, 4, 1, fullBlock(roof));
        frame.set(x, 3, 1, "lantern[hanging=true]");
    }
}
