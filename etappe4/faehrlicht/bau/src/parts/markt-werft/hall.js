import { HOUSES } from "../../../../entwurf/src/plan.js";
import { buildGableRoof } from "../../kit/gable-roof.js";
import { houseFrame } from "../../kit/house.js";
import { STYLES, fullBlock } from "../../kit/styles.js";
import { FLOOR_HEIGHT, buildWall, pick } from "../../kit/walls.js";
import { furnishHall } from "./hall-interior.js";

const HOUSE = HOUSES.find((house) => house.id === "bootsschuppen");
const FOUNDATION = 2;
/** The gate is as high as the walls, because boats have to pass. */
const EAVES = 7;
const GATE = 4;
const SEED = 431;

export function buildHall(canvas) {
    const { frame, half, back } = houseFrame(canvas, HOUSE);
    const style = STYLES[HOUSE.style];
    const middle = back / 2;
    const deep = -middle;
    frame.fill([-half, -FOUNDATION, back], [half, -1, 0], "stone");
    frame.fill([-half, 0, back], [half, 0, 0], floorAt);
    frame.fill([-half, 1, back], [half, EAVES + half + 2, 0], "air");
    const sides = [["east", [half, 0, middle], deep], ["west", [-half, 0, middle], deep], ["north", [0, 0, back], half]];
    sides.forEach(([facing, place, reach], index) => {
        const wall = frame.facing(facing, place);
        buildWall(wall, { half: reach, floors: 1, style, seed: SEED + index });
        raiseWall(wall, reach, style);
    });
    buildFront(frame, half, style);
    const parapet = findParapet(frame, half, back);
    buildGableRoof(frame, { z: middle, y: EAVES, halfLength: half, halfWidth: deep, style, wallAt: (across, up) => gableAt(across, up, style) });
    parapet.forEach(([x, z, wall]) => frame.set(x, EAVES, z, wall));
    const purlin = EAVES + deep;
    frame.fill([-half - 1, purlin, middle], [half + 1, purlin, middle], `${style.frame}[axis=x]`);
    for (const x of [-half, half]) {
        frame.fill([x, EAVES + 1, middle - 1], [x, EAVES + 2, middle - 1], "glass_pane");
        frame.fill([x, EAVES + 1, middle + 1], [x, EAVES + 2, middle + 1], "glass_pane");
    }
    return furnishHall(frame, { half, back, style, eaves: EAVES });
}

/** The railing of the street above touches one corner of the eaves and has to stay closed. */
function findParapet(frame, half, back) {
    const found = [];
    for (let x = -half - 1; x <= half + 1; x++) {
        for (let z = back - 1; z <= 1; z++) {
            const { name } = frame.get(x, EAVES, z);
            if (name.endsWith("_wall")) {
                found.push([x, z, name]);
            }
        }
    }
    return found;
}

/** Two rails for the cradle lead from the back wall out through the gate. */
function floorAt(x, _, z) {
    if (Math.abs(x) === 2) {
        return "stripped_dark_oak_log[axis=z]";
    }
    return z % 3 === 0 ? "stripped_spruce_log[axis=x]" : "spruce_planks";
}

const gableAt = (across, up, style) => (across === 0 || up === 0 || up === 3 ? `${style.frame}[axis=${across === 0 ? "y" : "z"}]` : pick(style.wall, across, up, SEED));

/** A band of small panes above the beam of the ground floor. */
function raiseWall(wall, reach, style) {
    for (let x = -reach; x <= reach; x++) {
        const isPost = Math.abs(x) === reach || x % 3 === 0;
        wall.set(x, FLOOR_HEIGHT + 1, 0, isPost ? `${style.frame}[axis=y]` : "glass_pane");
        wall.set(x, EAVES - 1, 0, `${style.frame}[axis=x]`);
    }
}

function buildFront(frame, half, style) {
    const top = EAVES - 1;
    frame.fill([-half, top, 0], [half, top, 0], `${style.frame}[axis=x]`);
    for (const side of [-1, 1]) {
        for (const x of [GATE, half]) {
            frame.fill([side * x, 1, 0], [side * x, top - 1, 0], `${style.frame}[axis=y]`);
        }
        frame.fill([side * (half - 1), 1, 0], [side * (half - 1), top - 1, 0], (x, y) => (y === 1 ? "stone_bricks" : pick(style.wall, x, y, SEED)));
        frame.set(side * (GATE - 1), top - 1, 0, `${style.wood}_stairs[facing=${side > 0 ? "east" : "west"},half=top]`);
        hangLeaf(frame, side, style);
        frame.set(side * (half + 1), 1, 1, "stone_bricks");
    }
    frame.fill([1 - GATE, 0, 0], [GATE - 1, 0, 0], (x) => (Math.abs(x) === 2 ? "stripped_dark_oak_log[axis=z]" : "stone_bricks"));
    frame.set(0, top, 1, `${fullBlock(style.wood)}`);
    frame.set(0, top - 1, 1, "lantern[hanging=true]");
}

/** Both leaves of the gate stand open against the wall. */
function hangLeaf(frame, side, { wood }) {
    for (let y = 1; y < EAVES - 1; y++) {
        for (let x = GATE; x <= GATE + 2; x++) {
            const isBrace = y === 1 || y === EAVES - 2 || x - GATE === Math.round((y - 1) / 1.6);
            frame.set(side * x, y, 1, `${isBrace ? wood : "spruce"}_trapdoor[facing=south,half=bottom,open=true]`);
        }
    }
}
