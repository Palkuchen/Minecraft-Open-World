import { GROUND, outward } from "./site.js";
import { buildFerryModel } from "./ferry-model.js";

const ROOM = { west: -163, east: -154, half: 5 };
const FLOOR = GROUND - 2;
const DOOR_WALL = [-153, -152];
const RIBS = [-163, -159, -155];
const ALCOVES = [-161, -157];
const CEILING = 83;
const PLASTER = "smooth_sandstone";
/** The highest free cell for every distance from the middle. */
const VAULT = [82, 82, 82, 81, 80, 78];
const LIGHTS = { "-161,-1": "soul_lantern", "-157,-1": "lantern", "-161,1": "waxed_copper_lantern", "-157,1": "candle[candles=4,lit=true]" };

export function buildVault(canvas) {
    hollowOut(canvas);
    buildEntrance(canvas);
    canvas.fill([ROOM.west, CEILING - 1, 0], [ROOM.east, CEILING - 1, 0], "polished_tuff_slab[type=top]");
    RIBS.forEach((x) => setRib(canvas, x));
    ALCOVES.forEach((x) => [-1, 1].forEach((side) => buildAlcove(canvas, x, side)));
    for (const x of ALCOVES) {
        canvas.set(x, CEILING - 1, 0, "polished_tuff");
        canvas.set(x, CEILING - 2, 0, "iron_chain[axis=y]");
        canvas.set(x, CEILING - 3, 0, "lantern[hanging=true]");
    }
    buildFerryModel(canvas, { x: -159, y: FLOOR + 1, z: 0 });
    hangWheel(canvas);
    furnish(canvas);
    return [{ name: "vault", at: [-157, FLOOR + 1, 4] }, { name: "vault, wheel", at: [-162, FLOOR + 1, 3] }];
}

function hollowOut(canvas) {
    const { west, east, half } = ROOM;
    canvas.fill([west - 1, FLOOR - 1, -half - 2], [DOOR_WALL[0], CEILING, half + 2], (x, y) => (y % 4 === 3 ? "polished_tuff" : "stone_bricks"));
    for (let x = west; x <= east; x++) {
        for (let z = -half; z <= half; z++) {
            const across = Math.abs(z);
            canvas.set(x, FLOOR, z, across === 3 || (x + z) % 2 === 0 ? "tuff_bricks" : "polished_andesite");
            canvas.fill([x, FLOOR + 1, z], [x, VAULT[across], z], "air");
            if (across > 2) {
                canvas.set(x, VAULT[across] + 1, z, `${PLASTER}_stairs[facing=${outward(z)},half=top]`);
            } else {
                canvas.set(x, CEILING, z, PLASTER);
            }
        }
    }
}

function buildEntrance(canvas) {
    const [inner, outer] = DOOR_WALL;
    canvas.fill([inner, GROUND + 1, -1], [outer, GROUND + 3, 1], "air");
    for (let z = -1; z <= 1; z++) {
        canvas.set(outer, GROUND, z, "polished_tuff");
        canvas.set(inner, GROUND, z, "tuff_brick_stairs[facing=east]");
        canvas.set(ROOM.east, FLOOR + 1, z, "tuff_brick_stairs[facing=east]");
    }
    for (const side of [-1, 1]) {
        for (const x of DOOR_WALL) {
            canvas.set(x, GROUND + 3, side, `tuff_brick_stairs[facing=${outward(side)},half=top]`);
        }
    }
}

/** Columns that lean into the ceiling like the ribs of a hull. */
function setRib(canvas, x) {
    for (const side of [-1, 1]) {
        const at = (z, y, state) => canvas.set(x, y, side * z, state);
        const under = (stone) => `${stone}_stairs[facing=${outward(side)},half=top]`;
        canvas.set(x, FLOOR + 1, side * 5, "chiseled_tuff_bricks");
        canvas.fill([x, FLOOR + 2, side * 5], [x, FLOOR + 4, side * 5], "polished_tuff");
        at(4, 80, "polished_tuff");
        at(4, 79, under("polished_tuff"));
        at(3, 81, "polished_tuff");
        at(3, 80, under("polished_tuff"));
        at(2, 82, "polished_tuff");
        at(2, 81, under("polished_tuff"));
        at(1, 82, "polished_tuff");
    }
    canvas.set(x, CEILING - 1, 0, "ochre_froglight");
}

function buildAlcove(canvas, x, side) {
    const z = side * (ROOM.half + 1);
    canvas.set(x, FLOOR + 1, z, "chiseled_tuff_bricks");
    canvas.fill([x, FLOOR + 2, z], [x, FLOOR + 3, z], "air");
    canvas.set(x, FLOOR + 3, z, `stone_brick_stairs[facing=${outward(side)},half=top]`);
    canvas.set(x, FLOOR + 2, z, LIGHTS[`${x},${side}`]);
}

/** The wheel of the first ferry: flat plates as a rim around a hub with four spokes. */
function hangWheel(canvas) {
    const { west } = ROOM;
    const hub = FLOOR + 4;
    canvas.fill([west - 1, FLOOR + 1, -4], [west - 1, CEILING - 1, 4], PLASTER);
    for (let dy = -2; dy <= 2; dy++) {
        for (let z = -2; z <= 2; z++) {
            const [long, short] = [Math.max(Math.abs(dy), Math.abs(z)), Math.min(Math.abs(dy), Math.abs(z))];
            if (long === 2 && short < 2) {
                canvas.set(west, hub + dy, z, "spruce_trapdoor[facing=east,half=bottom,open=true]");
            } else if (long === 1 && short === 0) {
                canvas.set(west, hub + dy, z, "dark_oak_fence");
            }
        }
    }
    canvas.set(west, hub, 0, "stripped_oak_log[axis=x]");
}

function furnish(canvas) {
    const floor = FLOOR + 1;
    canvas.set(ROOM.east, floor, 3, "cartography_table");
    canvas.set(ROOM.east, floor, 4, "barrel[facing=up]");
    canvas.set(ROOM.east, floor + 1, 4, "candle[candles=3,lit=true]");
    canvas.set(ROOM.east, floor, -4, "barrel[facing=west]");
    canvas.set(ROOM.east, floor + 1, -4, "waxed_copper_lantern");
    canvas.set(ROOM.east, floor, -3, "spruce_slab");
    canvas.set(-157, floor, -5, "spruce_stairs[facing=north]");
    canvas.set(-158, floor, -5, "spruce_stairs[facing=north]");
}
