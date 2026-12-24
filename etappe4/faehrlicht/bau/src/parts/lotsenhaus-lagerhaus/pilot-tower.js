import { fullBlock } from "../../kit/styles.js";
import { COPPER, PILOT } from "./pilot-plan.js";
import { bench, put } from "../gasthaus-garkueche/pieces.js";

const { tower, upper } = PILOT;
const { deck, eaves } = tower;
const REACH = 2;
/** Radius of every layer of the roof, from the eaves to the tip. */
const SPIRE = [3, 2, 2, 1, 1, 0, 0];
const TUBE = "waxed_lightning_rod[facing=south]";
/** Panes of each storey, one in every face that looks outside. */
const WINDOWS = [2, 3, upper + 2, upper + 3];

const RING = [-REACH, REACH].flatMap((far) => [-1, 0, 1].flatMap((side) => [[far, side], [side, far]]));

/** Three small rooms above each other, open to the house in the inner corner, with a lookout on top. */
export function buildTower(frame, style) {
    const view = frame.facing("south", [tower.x, 0, tower.z]);
    view.fill([-1, 1, -1], [1, eaves - 1, 1], "air");
    RING.forEach((cell) => raiseWall(view, cell, style));
    for (const floor of [upper, deck]) {
        view.fill([-1, floor, -1], [1, floor, 1], fullBlock(style.wood));
    }
    openCorner(view, style);
    buildLookout(view, style);
    raiseSpire(view, style);
    furnishBase(view, style);
    furnishGlobeRoom(view, style);
    return [
        { name: "corner nook in the tower", at: [tower.x + 1, 1, tower.z - 1] },
        { name: "globe room in the tower", at: [tower.x + 1, upper + 1, tower.z - 1] },
        { name: "lookout", at: [tower.x + 1, deck + 1, tower.z - 1] },
        { name: "lookout, beside the telescope", at: [tower.x - 1, deck + 1, tower.z - 1] },
    ];
}

function raiseWall(view, cell, style) {
    const [dx, dz] = cell;
    const isMiddle = dx === 0 || dz === 0;
    const alongX = Math.abs(dz) === REACH;
    for (let y = 1; y < eaves; y++) {
        let state = style.wall[0];
        if (y === upper || y === deck || y === eaves - 1) {
            state = `${style.frame}[axis=${alongX ? "x" : "z"}]`;
        } else if (y === 1) {
            state = "stone_bricks";
        } else if (isMiddle && WINDOWS.includes(y) && (dx < 0 || dz > 0)) {
            state = "glass_pane";
        }
        view.set(dx, y, dz, state);
    }
    if (isMiddle && (dx < 0 || dz > 0)) {
        const side = dx < 0 ? "west" : "south";
        const [outX, outZ] = [Math.sign(dx), Math.sign(dz)];
        view.set(dx + outX, upper + 1, dz + outZ, `${style.wood}_trapdoor[facing=${side},half=top]`);
        view.set(dx + outX, upper + 2, dz + outZ, "potted_fern");
    }
}

/** Both lower rooms are part of the house, the lookout has only the door at the end of its stair. */
function openCorner(view, style) {
    for (const base of [0, upper]) {
        view.fill([REACH, base + 1, -1], [REACH, base + 3, -1], "air");
        view.fill([1, base + 1, -REACH], [1, base + 3, -REACH], "air");
    }
    view.set(REACH, 3, -REACH, `${style.frame}[axis=x]`);
    view.fill([REACH, deck + 1, -1], [REACH, deck + 2, -1], "air");
}

function buildLookout(view, style) {
    const glazed = RING.filter(([dx, dz]) => dx < 0 || dz > 0 || (dx === REACH && dz === 1));
    glazed.forEach(([dx, dz]) => {
        const isMiddle = dx === 0 || dz === 0;
        view.fill([dx, deck + 2, dz], [dx, deck + 3, dz], isMiddle ? "glass_pane" : `${style.frame}[axis=y]`);
    });
    put(view, [
        [0, deck + 1, 0, `${style.wood}_fence`],
        [0, deck + 2, 0, "waxed_cut_copper_slab"],
        [0, deck + 2, 1, TUBE],
        [0, deck + 2, 2, TUBE],
        [0, deck + 2, 3, "waxed_copper_bulb[lit=true]"],
        [0, deck + 3, 2, "glass_pane"],
        [0, eaves, 0, fullBlock(style.wood)],
        [-1, eaves - 1, 1, "lantern[hanging=true]"],
        [1, eaves - 1, 1, "lantern[hanging=true]"],
    ]);
}

const within = (radius, dx, dz) => Math.max(Math.abs(dx), Math.abs(dz)) <= radius && Math.abs(dx) + Math.abs(dz) <= radius + 1;

/** A steep copper cap. The ball on its tip drops at noon, so that ships can set their clocks. */
function raiseSpire(view, style) {
    SPIRE.forEach((radius, layer) => {
        const above = SPIRE[layer + 1] ?? -1;
        for (let dx = -radius; dx <= radius; dx++) {
            for (let dz = -radius; dz <= radius; dz++) {
                if (within(radius, dx, dz)) {
                    view.set(dx, eaves + layer, dz, capAt(radius, above, dx, dz));
                }
            }
        }
    });
    const tip = eaves + SPIRE.length;
    put(view, [
        [0, tip, 0, "waxed_oxidized_lightning_rod"],
        [0, tip + 1, 0, "ochre_froglight"],
        [0, tip + 2, 0, "waxed_oxidized_lightning_rod"],
    ]);
}

function capAt(radius, above, dx, dz) {
    if (radius === 0 || within(above, dx, dz)) {
        return COPPER;
    }
    if (Math.abs(dx) >= Math.abs(dz)) {
        return `${COPPER}_stairs[facing=${dx > 0 ? "west" : "east"}]`;
    }
    return `${COPPER}_stairs[facing=${dz > 0 ? "north" : "south"}]`;
}

/** Two or three people sit around a small table between the windows. */
function furnishBase(view, { wood }) {
    view.fill([-1, 1, -1], [1, 1, 1], "spruce_slab");
    bench(view, [-1, 1, 0], [-1, 0], wood, "west");
    bench(view, [0, 1, 1], [0, 1], wood, "south");
    put(view, [
        [-1, 1, 1, "spruce_planks"],
        [-1, 2, 1, "lantern"],
        [0, 1, 0, `${wood}_fence`],
        [0, 2, 0, `${wood}_pressure_plate`],
        [1, 1, 1, "spruce_planks"],
        [1, 2, 1, "potted_flowering_azalea_bush"],
    ]);
}

/** A globe as big as a head on a turned foot. */
function furnishGlobeRoom(view, { wood }) {
    put(view, [
        [0, upper + 1, 0, `${wood}_fence`],
        [0, upper + 2, 0, "waxed_weathered_copper_grate"],
        [0, upper + 3, 0, "end_rod[facing=up]"],
        [-1, upper + 1, 1, "bookshelf"],
        [-1, upper + 2, 1, "lantern"],
        [1, upper + 1, 1, "bookshelf"],
        [1, upper + 2, 1, "candle[candles=3,lit=true]"],
        [-1, upper + 1, -1, "spruce_stairs[facing=west]"],
    ]);
}
