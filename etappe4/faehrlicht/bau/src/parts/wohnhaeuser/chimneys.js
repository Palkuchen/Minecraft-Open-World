import { plainWall } from "./shell.js";
import { pick } from "../../kit/walls.js";

const STONES = ["stone_bricks", "stone_bricks", "stone_bricks", "cobblestone"];
const ABOVE_EAVES = 7;

/** A slim brick stack with a cap. */
export function buildSlimChimney({ frame, half, eaves, middle }, { x = half - 2, z = middle - 2 } = {}) {
    const top = eaves + ABOVE_EAVES;
    frame.fill([x, eaves, z], [x, top, z], "bricks");
    frame.set(x, top + 1, z, "brick_wall");
}

/** Two flues in one block of stone, each with its own pot. */
export function buildTwinChimney({ frame, half, eaves, middle, seed }, { x = half - 2, z = middle - 2 } = {}) {
    const top = eaves + ABOVE_EAVES;
    frame.fill([x - 1, eaves, z], [x + 1, top - 1, z], (at, y) => pick(STONES, at, y, seed));
    frame.set(x - 1, top, z, "stone_brick_slab");
    frame.set(x + 1, top, z, "stone_brick_slab");
    frame.set(x, top, z, "stone_bricks");
    frame.set(x, top + 1, z, "stone_brick_slab");
    for (const side of [-1, 1]) {
        frame.set(x + side, top, z, "stone_bricks");
        frame.set(x + side, top + 1, z, "brick_wall");
    }
}

/** Someone is cooking: smoke rises from a hidden fire. */
export function buildSmokingChimney({ frame, half, eaves, middle }, { x = half - 2, z = middle - 2 } = {}) {
    const top = eaves + ABOVE_EAVES;
    frame.fill([x, eaves, z], [x, top, z], "mud_bricks");
    frame.set(x, top + 1, z, "campfire[lit=true]");
    for (const [side, dx, dz] of [["east", 1, 0], ["west", -1, 0], ["south", 0, 1], ["north", 0, -1]]) {
        frame.set(x + dx, top + 1, z + dz, `spruce_trapdoor[facing=${side},half=bottom,open=true]`);
        frame.set(x + dx, top, z + dz, `mud_brick_stairs[facing=${{ east: "west", west: "east", south: "north", north: "south" }[side]},half=top]`);
    }
}

/** A broad hearth built against the outside of the wall, getting narrower towards the top. */
export function buildOuterChimney(h, { side = "right", x = -2 } = {}) {
    const { eaves, seed } = h;
    const { wall } = h.sides[side];
    const top = eaves + ABOVE_EAVES;
    const stone = (at, y) => pick(STONES, at, y, seed);
    plainWall(h, wall, [x - 1, 2], [x + 1, 3]);
    wall.fill([x - 1, 1, 1], [x + 1, 3, 1], stone);
    wall.set(x - 1, 4, 1, "stone_brick_stairs[facing=east]");
    wall.set(x + 1, 4, 1, "stone_brick_stairs[facing=west]");
    if (h.floors > 1) {
        plainWall(h, wall, [x - 1, 6], [x + 1, 7]);
        wall.set(x - 1, 4, 1, "stone_brick_stairs[facing=east]");
        wall.set(x + 1, 4, 1, "stone_brick_stairs[facing=west]");
    }
    wall.fill([x, 4, 1], [x, top, 1], stone);
    wall.set(x, top + 1, 1, "stone_brick_wall");
    wall.set(x, 1, 2, "stone_brick_stairs[facing=north]");
}
