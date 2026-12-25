import { fullBlock } from "../../kit/styles.js";
import { FLOOR_HEIGHT, pick } from "../../kit/walls.js";

const UPPER = FLOOR_HEIGHT;

/** A bay window on the first floor that hangs on brackets under the eaves. */
export function buildOriel(h, { side = "front", x: middle = 0, half = 1, wood = h.style.wood }) {
    const { style, open, seed } = h;
    const { wall } = h.sides[side];
    const [from, to] = [middle - half, middle + half];
    wall.fill([from - 1, UPPER + 1, 1], [to + 1, UPPER + 3, 1], "air");
    wall.fill([from - 1, UPPER + 1, 0], [to + 1, UPPER + 3, 0], (x, y) => pick(style.wall, x, y, seed));
    for (let x = from; x <= to; x++) {
        const isEnd = x === from || x === to;
        wall.set(x, UPPER, 1, `${wood}_stairs[facing=${isEnd ? (x === from ? "east" : "west") : "north"},half=top]`);
        wall.set(x, UPPER + 1, 1, fullBlock(wood));
        wall.fill([x, UPPER + 2, 1], [x, UPPER + 3, 1], half > 1 && isEnd ? `${style.frame}[axis=y]` : "glass_pane");
        wall.set(x, UPPER + 4, 1, `${style.frame}[axis=x]`);
        wall.fill([x, UPPER + 1, 0], [x, UPPER + 3, 0], "air");
        if (open) {
            wall.set(x, UPPER + 1, 0, `${wood}_slab[type=top]`);
        }
    }
}

/** A deck over the front door on posts, with a door of its own. */
export function buildBalcony(h, { x: middle = 0, half = 2, depth = 2, posts = true, wood = h.style.wood }) {
    const { frame, style, plan, seed } = h;
    const door = `${plan.accent ?? style.wood}_door`;
    const [from, to] = [middle - half, middle + half];
    frame.fill([from, UPPER, 1], [to, UPPER, depth], `${wood}_slab[type=top]`);
    for (let x = from; x <= to; x++) {
        const isEnd = x === from || x === to;
        frame.set(x, UPPER, depth, isEnd ? `${style.frame}[axis=y]` : `${style.frame}[axis=x]`);
        frame.set(x, UPPER + 1, depth, `${wood}_fence`);
        if (isEnd) {
            for (let z = 1; z < depth; z++) {
                frame.set(x, UPPER, z, `${style.frame}[axis=z]`);
                frame.set(x, UPPER + 1, z, `${wood}_fence`);
            }
            if (posts) {
                frame.fill([x, 1, depth], [x, UPPER - 1, depth], `${style.wood}_fence`);
            } else {
                frame.set(x, UPPER - 1, 1, `${style.wood}_stairs[facing=north,half=top]`);
            }
        }
    }
    frame.set(from, UPPER + 2, depth, "lantern");
    frame.set(to, UPPER + 2, depth, pick(["potted_fern", "potted_oxeye_daisy", "potted_cornflower"], seed, 1, 3));
    frame.fill([middle - 1, UPPER + 1, 1], [middle + 1, UPPER + 3, 1], "air");
    frame.set(middle, UPPER + 1, 0, `${door}[facing=north,half=lower]`);
    frame.set(middle, UPPER + 2, 0, `${door}[facing=north,half=upper]`);
    frame.set(middle, UPPER + 3, 0, `${style.frame}[axis=x]`);
}

/** Boxes full of flowers below the windows of the first floor. */
export function buildFlowerBoxes(h, { side = "front", xs, y = UPPER + 1, flowers = ["cornflower", "oxeye_daisy", "azure_bluet"], wood = h.plan.accent ?? h.style.wood }) {
    const { wall } = h.sides[side];
    for (const middle of xs) {
        for (let x = middle - 1; x <= middle + 1; x++) {
            wall.set(x, y, 1, x === middle ? "moss_block" : "rooted_dirt");
            const above = wall.get(x, y + 1, 1).name;
            if (!above.endsWith("_trapdoor")) {
                wall.set(x, y + 1, 1, flowers[(x - middle + 1) % flowers.length]);
            }
            wall.setIfAir(x, y, 2, `${wood}_trapdoor[facing=south,half=bottom,open=true]`);
            wall.setIfAir(x, y - 1, 1, `${h.style.wood}_stairs[facing=north,half=top]`);
        }
    }
}

/** A solid flight of stone along the side wall leads to a flat under the roof. */
export function buildOuterStair(h, { side = "right", mirror = false }) {
    const { style, plan, seed } = h;
    const { wall } = h.sides[side];
    const at = (x) => (mirror ? -x : x);
    const stone = (x, y) => pick(["stone_bricks", "stone_bricks", "cobblestone"], x, y, seed);
    const door = `${plan.accent ?? style.wood}_door`;
    for (let step = 0; step < UPPER; step++) {
        const x = at(step - UPPER);
for (let y = 1; y < UPPER; y++) {
            if (wall.get(x, y, 0).name === "glass_pane") {
                wall.set(x, y, 0, pick(style.wall, x, y, seed));
            }
        }
        wall.fill([x, 1, 1], [x, UPPER, 1], "air");
        for (const z of [1, 2]) {
            if (step > 0) {
                wall.fill([x, 1, z], [x, step, z], stone);
            }
            wall.set(x, step + 1, z, `stone_brick_stairs[facing=${mirror ? "west" : "east"}]`);
        }
        if (step > 0) {
            wall.set(x, step + 1, 2, "stone_bricks");
            wall.set(x, step + 2, 2, "stone_brick_slab");
        }
    }
    for (let x = 0; x <= 3; x++) {
        wall.fill([at(x), UPPER, 1], [at(x), UPPER, 2], `${style.wood}_slab[type=top]`);
        wall.set(at(x), UPPER + 1, 2, `${style.wood}_fence`);
        wall.setIfAir(at(x), UPPER - 1, 2, `${style.wood}_trapdoor[facing=south,half=top]`);
    }
    wall.set(at(3), UPPER + 1, 1, `${style.wood}_fence`);
    wall.fill([at(3), 1, 2], [at(3), UPPER, 2], `${style.frame}[axis=y]`);
    wall.set(at(3), UPPER + 2, 2, "lantern");
    wall.fill([at(-1), UPPER + 1, 1], [at(1), UPPER + 3, 1], "air");
    wall.set(at(0), UPPER + 1, 0, `${door}[facing=north,half=lower]`);
    wall.set(at(0), UPPER + 2, 0, `${door}[facing=north,half=upper]`);
    wall.set(at(1), 1, 1, "barrel[facing=up]");
    wall.set(at(1), 1, 2, "barrel[facing=south]");
}
