import { buildGableRoof } from "../../kit/gable-roof.js";
import { fullBlock } from "../../kit/styles.js";
import { buildCrossGable } from "../gasthaus-garkueche/roof-tools.js";
import { STORE } from "./store-plan.js";

const { half, back, middle, eaves } = STORE;
const CROSS = { x: 0, y: eaves, face: 0, half: 5, reach: 5 };
const BOARDS = "stripped_oak_log[axis=y]";
const HALF_WIDTH = 7;
const RIDGE = eaves + HALF_WIDTH + 1;
/** A second small roof stands on the ridge and lets light into the loft. */
const LANTERN = { half: 5, width: 2 };
const TRUSSES = [-6, -2, 2, 6];
const OPENINGS = [[-3, 2], [-3, 3], [3, 2], [3, 3]];

export function buildStoreRoof(frame, style) {
    buildGableRoof(frame, { z: middle, y: eaves, halfLength: half, halfWidth: HALF_WIDTH, style, wallAt: (across, up) => gableAt(across, up, style) });
    frame.fill([-half - 1, RIDGE - 1, middle], [half + 1, RIDGE - 1, middle], `${style.frame}[axis=x]`);
    const boards = { ...style, wall: [BOARDS], keel: "stripped_dark_oak_log" };
    for (const side of [frame, frame.facing("north", [0, 0, back])]) {
        buildCrossGable(side, { ...CROSS, style: boards, seed: 0, open: true });
        side.fill([-1, eaves + 1, 0], [1, eaves + 1, 0], "glass_pane");
        side.set(0, eaves + 2, 0, "glass_pane");
    }
    raiseLantern(frame, style);
    setTrusses(frame, style);
}

function gableAt(across, up, { frame: post }) {
    if (up === 0 || up === 4) {
        return `${post}[axis=z]`;
    }
    if (across === 0) {
        return `${post}[axis=y]`;
    }
    return OPENINGS.some(([x, y]) => x === across && y === up) ? "glass_pane" : BOARDS;
}

function raiseLantern(frame, style) {
    const { width } = LANTERN;
    const sill = RIDGE - width;
    const length = LANTERN.half;
    frame.fill([1 - length, sill, middle - 1], [length - 1, RIDGE + 1, middle + 1], "air");
    for (let x = -length; x <= length; x++) {
        const isEnd = Math.abs(x) === length;
        const isPost = isEnd || x % 3 === 0;
        for (const side of [-1, 1]) {
            frame.set(x, sill, middle + side * width, `${style.frame}[axis=x]`);
            frame.set(x, sill + 1, middle + side * width, isPost ? `${style.frame}[axis=y]` : "glass_pane");
            frame.set(x, sill + 2, middle + side * width, `${style.frame}[axis=x]`);
        }
        for (let across = 1 - width; isEnd && across < width; across++) {
            frame.fill([x, sill, middle + across], [x, sill + 2 + width - Math.abs(across), middle + across], BOARDS);
        }
    }
    for (let x = -length - 1; x <= length + 1; x++) {
        const material = Math.abs(x) > length ? "spruce" : style.tiles;
        for (let across = -width - 1; across <= width + 1; across++) {
            const y = sill + 2 + width + 1 - Math.abs(across);
            if (across === 0) {
                frame.set(x, y, middle, fullBlock(material));
                frame.set(x, y + 1, middle, `${style.wood}_slab`);
            } else {
                frame.set(x, y, middle + across, `${material}_stairs[facing=${across > 0 ? "north" : "south"}]`);
            }
        }
    }
}

/** Tie beams with a king post and struts. Lamps hang between them. */
function setTrusses(frame, { frame: post, wood }) {
    for (const x of TRUSSES) {
        frame.fill([x, eaves, middle - HALF_WIDTH + 1], [x, eaves, middle + HALF_WIDTH - 1], `${post}[axis=z]`);
        frame.fill([x, eaves + 1, middle], [x, RIDGE - LANTERN.width - 1, middle], `${post}[axis=y]`);
        const collar = RIDGE - LANTERN.width - 1;
        frame.fill([x, collar, middle - LANTERN.width], [x, collar, middle + LANTERN.width], `${post}[axis=z]`);
        for (const side of [-1, 1]) {
            frame.set(x, eaves + 1, middle + side, `${wood}_stairs[facing=${side > 0 ? "north" : "south"}]`);
        }
        for (const z of [middle - 4, middle + 4]) {
            frame.set(x, eaves - 1, z, "lantern[hanging=true]");
        }
    }
}
