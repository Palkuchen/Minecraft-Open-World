import { footprint } from "../../../entwurf/src/houses.js";
import { LEVELS } from "../../../entwurf/src/plan.js";
import { bed, chair, hearth, shelf, table } from "./furniture.js";
import { buildGableRoof } from "./gable-roof.js";
import { buildHullRoof } from "./hull-roof.js";
import { STYLES, fullBlock } from "./styles.js";
import { FLOOR_HEIGHT, buildWall, pick } from "./walls.js";

const FOUNDATION = 2;

/** Local view of a house: the front wall stands at z = 0, the rooms lie at negative z. */
export function houseFrame(canvas, house) {
    const box = footprint(house);
    const door = house.door ?? "east";
    const { ground } = LEVELS[house.level];
    const origin = { east: [box.east, ground, house.z], south: [house.x, ground, box.south], north: [house.x, ground, box.north] }[door];
    const [width, depth] = door === "east" ? [house.wide, house.deep] : [house.deep, house.wide];
    return { frame: canvas.facing(door, origin), half: (width - 1) / 2, back: -(depth - 1) };
}

/**
 * Walls, floors and roof of a home. The roof runs along the street, as in the draft along the longer side.
 * Between close neighbours the ends of a hull have to be shorter.
 */
export function buildHouseShell(canvas, house, { ends = 2 } = {}) {
    const { frame, half, back } = houseFrame(canvas, house);
    const style = STYLES[house.style];
    const { floors } = house;
    const eaves = floors * FLOOR_HEIGHT + 1;
    const seed = house.x * 3 + house.z;
    frame.fill([-half, -FOUNDATION, back], [half, -1, 0], "stone");
    frame.fill([-half, 0, back], [half, 0, 0], fullBlock(style.wood));
    frame.fill([-half, 1, back], [half, eaves + half + 6, 0], "air");
    for (let floor = 1; floor < floors; floor++) {
        frame.fill([-half, floor * FLOOR_HEIGHT, back], [half, floor * FLOOR_HEIGHT, 0], fullBlock(style.wood));
    }
    const deep = -back / 2;
    buildWall(frame.facing("east", [half, 0, back / 2]), { half: deep, floors, style, seed: seed + 1 });
    buildWall(frame.facing("west", [-half, 0, back / 2]), { half: deep, floors, style, seed: seed + 2 });
    buildWall(frame.facing("north", [0, 0, back]), { half, floors, style, seed: seed + 3 });
    buildWall(frame, { half, floors, style, door: true, recessed: true, seed });
    const roof = { z: back / 2, y: eaves, halfLength: half, halfWidth: deep, style };
    if (house.roof === "hull") {
        closeEnds(frame, roof, style, seed);
        buildHullRoof(frame, { ...roof, ends });
    } else {
        const beam = (across, up) => (across === 0 || up === 0 ? `${style.frame}[axis=y]` : pick(style.wall, across, up, seed));
        buildGableRoof(frame, { ...roof, wallAt: beam });
    }
    return { frame, half, back, style, eaves, floors };
}

/** Under a hull the end walls grow until they meet the planks. */
function closeEnds(frame, { z, y, halfLength, halfWidth }, style, seed) {
    for (const x of [-halfLength, halfLength]) {
        for (let across = -halfWidth; across <= halfWidth; across++) {
            for (let up = 0; up < 4; up++) {
                frame.set(x, y + up, z + across, pick(style.wall, across, up, seed));
            }
        }
    }
}

/** One room with hearth, bed, table and shelf. With a second floor the bed stands upstairs. */
export function furnishHome({ frame, half, back, style, eaves, floors }, name) {
    const { wood } = style;
    const chimney = floors * FLOOR_HEIGHT + 7;
    hearth(frame.facing("east", [-half + 1, 0, back / 2]), chimney);
    const upstairs = (floors - 1) * FLOOR_HEIGHT;
    if (floors > 1) {
        buildStair(frame, { half, back, wood });
        frame.set(0, upstairs - 1, back / 2, "lantern[hanging=true]");
    }
    bed(frame.facing("south", [half - 1, upstairs, back + 1]), wood, pick(["light_blue", "yellow", "white", "orange"], half, back, eaves));
    table(frame.facing("south", [half - 2, 0, -3]), wood, 1);
    chair(frame.facing("south", [half - 3, 0, -3]), wood, "west");
    if (floors > 1) {
        frame.set(-half + 1, upstairs + 1, -1, "barrel[facing=up]");
        frame.set(-half + 2, upstairs + 1, -1, "potted_fern");
    } else {
        shelf(frame.facing("south", [1, 0, back + 1]), wood, 2);
    }
    frame.set(half - 1, 1, -2, "barrel[facing=up]");
    frame.set(-half + 1, 1, -2, "composter[level=0]");
    frame.fill([-half + 1, eaves - 1, back / 2], [half - 1, eaves - 1, back / 2], `${style.frame}[axis=x]`);
    frame.set(1, eaves - 2, back / 2, "lantern[hanging=true]");
    const visits = [{ name: `${name}, room`, at: frame.toWorld(0, 1, back / 2) }];
    return floors > 1 ? [...visits, { name: `${name}, upstairs`, at: frame.toWorld(0, upstairs + 1, back / 2) }] : visits;
}

/** Climbs along the back wall to the right. */
function buildStair(frame, { half, back, wood }) {
    const start = half - FLOOR_HEIGHT - 1;
    for (let step = 0; step < FLOOR_HEIGHT; step++) {
        const x = start - step + 1;
        frame.set(x, step + 1, back + 1, `${wood}_stairs[facing=west]`);
        if (step > 0) {
            frame.set(x, FLOOR_HEIGHT, back + 1, step === FLOOR_HEIGHT - 1 ? `${wood}_stairs[facing=west]` : "air");
        }
        if (step === 1 || step === 2) {
            frame.set(x, FLOOR_HEIGHT + 1, back + 2, `${wood}_fence`);
        }
        if (step > 1) {
            frame.set(x, step, back + 1, `${wood}_stairs[facing=east,half=top]`);
        }
    }
    frame.set(start + 1, FLOOR_HEIGHT, back + 1, "air");
}
