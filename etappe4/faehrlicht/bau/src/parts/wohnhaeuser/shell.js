import { Canvas } from "../../core/canvas.js";
import { buildGableRoof } from "../../kit/gable-roof.js";
import { houseFrame } from "../../kit/house.js";
import { buildHullRoof } from "../../kit/hull-roof.js";
import { STYLES, fullBlock } from "../../kit/styles.js";
import { FLOOR_HEIGHT, buildWall, pick } from "../../kit/walls.js";
import { HOMES } from "../../zones.js";
import { footprint } from "../../../../entwurf/src/houses.js";

const FOUNDATION = 2;
const LONGEST_END = 2;
/** Calm plaster instead of a mix of tones. */
const PLASTER = [["white_terracotta"], ["smooth_sandstone"], ["calcite"], ["yellow_terracotta"]];
/** Ground floors that differ from the plaster above. */
const BASES = {
    stone: ["stone_bricks", "stone_bricks", "stone_bricks", "andesite"],
    mud: ["mud_bricks", "mud_bricks", "packed_mud"],
    tuff: ["tuff_bricks", "tuff_bricks", "polished_tuff"],
    spruce: ["spruce_planks"],
    oak: ["oak_planks"],
};

/** Two homes of this part may stand close together. Each may only build where it is the nearer one. */
export function homeCanvas(canvas, home) {
    const distance = (box, x, z) => Math.max(box.west - x, x - box.east, box.north - z, z - box.south);
    const own = footprint(home);
    const others = HOMES.filter((other) => other !== home && other.level === home.level).map(footprint);
    const ownerAt = (x, y, z) => (others.every((box) => distance(box, x, z) > distance(own, x, z)) ? canvas.ownerAt(x, y, z) : "another home");
    return new Canvas(canvas.world, canvas.part, ownerAt);
}

/** The four sides of a house, each seen from outside with its outer face at z = 0. */
function sidesOf({ frame, half, back }) {
    return {
        front: { wall: frame, reach: half },
        right: { wall: frame.facing("east", [half, 0, back / 2]), reach: -back / 2 },
        left: { wall: frame.facing("west", [-half, 0, back / 2]), reach: -back / 2 },
        back: { wall: frame.facing("north", [0, 0, back]), reach: half },
    };
}

/** The same house for plants and other loose things, which simply end where the neighbour begins. */
export function gardenOf(h) {
    const view = houseFrame(homeCanvas(h.canvas, h.home), h.home);
    return { ...h, frame: view.frame, sides: sidesOf(view) };
}

/** Walls, floors and roof. `ends` says how far a hull reaches beyond the left and the right wall. */
export function buildShell(canvas, home, plan) {
    const { frame, half, back } = houseFrame(canvas, home);
    const style = { ...STYLES[home.style], wall: PLASTER[home.style] };
    const { floors } = home;
    const middle = back / 2;
    const eaves = floors * FLOOR_HEIGHT + 1;
    const seed = home.x * 3 + home.z;
    frame.fill([-half, -FOUNDATION, back], [half, -1, 0], "stone");
    frame.fill([-half, 0, back], [half, 0, 0], fullBlock(style.wood));
    frame.fill([-half, 1, back], [half, eaves + half + 6, 0], "air");
    if (floors > 1) {
        frame.fill([-half, FLOOR_HEIGHT, back], [half, FLOOR_HEIGHT, 0], fullBlock(style.wood));
    }
    const sides = sidesOf({ frame, half, back });
    const passes = plan.base ? [[style, floors], [{ ...style, wall: BASES[plan.base] }, 1]] : [[style, floors]];
    passes.forEach(([look, height]) => {
        Object.entries(sides).forEach(([name, { wall, reach }], index) => {
            const isFront = name === "front";
            buildWall(wall, { half: reach, floors: height, style: look, door: isFront, recessed: isFront, seed: seed + index });
        });
    });
    const h = { canvas, frame, half, back, middle, style, eaves, floors, sides, seed, home, open: home.open, plan };
    paintShutters(h, plan.accent);
    buildRoof(h);
    return h;
}

/** Shutters and door get the color of the house. */
function paintShutters({ canvas, home, style, eaves }, accent) {
    if (!accent) {
        return;
    }
    const box = footprint(home);
    const [, ground] = houseFrame(canvas, home).frame.toWorld(0, 0, 0);
    canvas.fill([box.west - 1, ground + 1, box.north - 1], [box.east + 1, ground + eaves, box.south + 1], (x, y, z) => {
        const { name, text } = canvas.get(x, y, z);
        const isShutter = name === `${style.wood}_trapdoor` && text.includes("open=true");
        return isShutter || name === `${style.wood}_door` ? text.replace(style.wood, accent) : text;
    });
}

function buildRoof(h) {
    const { frame, half, middle, style, eaves, seed, home, plan } = h;
    const roof = { z: middle, y: eaves, halfLength: half, halfWidth: -middle, style };
    if (home.roof === "hull") {
        const [left, right] = plan.ends ?? [1, 1];
        buildHullRoof(halfOf(frame, (x) => x < 0), { ...roof, ends: left });
        buildHullRoof(halfOf(frame, (x) => x >= 0), { ...roof, ends: right });
        closeEnds(h);
        fillBehindStems(h);
        return;
    }
    const wallAt = (across, up) => (across === 0 || up === 0 ? `${style.frame}[axis=${up === 0 && across !== 0 ? "z" : "y"}]` : pick(style.wall, across, up, seed));
    buildGableRoof(frame, { ...roof, wallAt });
    const purlin = eaves - middle;
    frame.fill([-half - 1, purlin, middle], [half + 1, purlin, middle], `${style.frame}[axis=x]`);
    for (const x of [-half, half]) {
        for (const across of [-1, 1]) {
            frame.fill([x, eaves + 1, middle + across], [x, eaves + 2, middle + across], "glass_pane");
        }
    }
}

/** Lets a kit piece build only one end of the roof, because both ends may have a different length. */
function halfOf(frame, holds) {
    return {
        isAir: (...place) => frame.isAir(...place),
        set: (x, y, z, state) => holds(x) && frame.set(x, y, z, state),
    };
}

/** Under a hull the end walls grow until they meet the planks. */
function closeEnds({ frame, half, back, style, eaves, seed }) {
    for (const x of [-half, half]) {
        for (let z = back; z <= 0; z++) {
            for (let y = eaves; frame.isAir(x, y, z) && y < eaves - back; y++) {
                frame.set(x, y, z, pick(style.wall, z, y, seed));
            }
        }
    }
}

/** Where the end planks meet the stem they are full blocks, or the sky would shine through beside it. */
function fillBehindStems({ frame, half, middle, eaves }) {
    for (let x = -half - LONGEST_END; x <= half + LONGEST_END; x++) {
        for (let y = eaves; y <= eaves + half + LONGEST_END; y++) {
            const { name } = frame.get(x, y, middle);
            if (name.endsWith("_stairs")) {
                frame.set(x, y, middle, fullBlock(name.replace("_stairs", "")));
            }
        }
    }
}

/** Gives back a plain piece of wall where a feature needs it, and takes away what hangs in front. */
export function plainWall({ style, seed }, wall, [x0, y0], [x1, y1]) {
    wall.fill([x0, y0, 0], [x1, y1, 0], (x, y) => pick(style.wall, x, y, seed));
    wall.fill([x0, y0 - 1, 1], [x1, y1, 1], "air");
}
