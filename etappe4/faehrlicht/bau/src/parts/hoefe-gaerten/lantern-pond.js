import { chance } from "../../../../entwurf/src/noise.js";
import { patch } from "../../../../entwurf/src/relief.js";
import { buildBench } from "../laternenplatz/street-furniture.js";
import { bush, clear, eachColumn, pick, site } from "./ground.js";
import { floatLights } from "./pond-lights.js";
import { growWillow } from "./willow.js";

const GARDEN = site("lichterteich");
const RIM = 11.9;
const POND = { dx: 2.5, dz: 0.5, radius: 5.7 };
const SHALLOWS = 0.9;
const FLOOR = { deep: ["mud", "cobbled_deepslate", "mud", "tuff"], shallow: ["gravel", "clay", "gravel", "moss_block"] };
const SHORE = ["moss_block", "moss_block", "moss_block", "tuff", "moss_block"];
const SHORE_PLANTS = ["fern", "large_fern", "tall_grass", "short_grass", null, "blue_orchid", "fern", null];
const MEADOW = ["short_grass", null, "white_tulip", null, "fern", "azure_bluet", null, "short_grass", "lily_of_the_valley", null];
const HEDGE = ["azalea_leaves", "oak_leaves", "azalea_leaves"];
const SEED = 61;
const WILLOW = { dx: -5, dz: -2 };
const ISLET = [[2, 0], [3, 0], [2, 1], [3, 1], [2, -1], [1, 0], [1, 1]];
/** The way over the water. Every second stone lies just below the surface. */
const STONES = [[9, 2], [8, 2], [7, 2], [7, 3], [6, 3], [5, 3], [5, 2], [4, 2], [4, 1], [0, 1], [0, 2], [-1, 2], [-2, 2], [-3, 2], [-3, 1]];
const PATH = [[12, 4], [11, 4], [11, 3], [10, 3], [10, 2], [9, 3], [10, 5], [9, 5], [9, 6], [8, 6], [8, 7], [7, 7], [6, 7], [5, 8], [4, 8], [3, 8], [2, 8], [1, 8], [0, 7], [-1, 7], [-1, 6], [-2, 6], [-3, 5], [-4, 4], [-4, 3], [-5, 3], [10, 1], [10, 0], [10, -1], [9, -2], [9, -3], [8, -4], [8, -5], [7, -6], [6, -7], [5, -7], [4, -8], [4, -9], [3, -10], [3, -11]];
const BENCHES = [{ dx: 3, dz: 9, facing: "north" }, { dx: 9, dz: -5, facing: "west" }];
const VIEW = 6;
const ROCKS = [[-2, -5], [-1, -6], [8, -3], [6, 6], [-3, 4]];
const LOW_LIGHTS = [[-10, 5], [-7, 8], [-7, -8], [6, -9]];
const BUSHES = [[-9, 7, 1.4], [-3, 10, 1.4], [8, -8, 1.6], [-2, -10, 1.8], [9, 8, 1.3]];

export function buildLanternPond(canvas) {
    const { x, z, ground } = GARDEN;
    clear(canvas, GARDEN, RIM, 14);
    digPond(canvas);
    layPath(canvas);
    raiseIslet(canvas);
    layStones(canvas);
    floatLights(canvas, GARDEN, waterDepth);
    growWillow(canvas, [x + WILLOW.dx, ground, z + WILLOW.dz]);
    BENCHES.forEach(({ dx, dz, facing }) => buildBench(canvas, [x + dx, ground, z + dz], facing));
    plantGarden(canvas);
    const feet = ground + 1;
    return [
        { name: "lantern pond, islet in the middle", at: [x + 1, feet, z] },
        { name: "lantern pond, way in from the east", at: [x + 11, feet, z + 4] },
        { name: "lantern pond, way in from the north", at: [x + 3, feet, z - 11] },
        { name: "lantern pond, under the willow", at: [x - 4, feet, z + 2] },
        { name: "lantern pond, south bench", at: [x + 3, feet, z + 8] },
    ];
}

/** 0 on land, otherwise the number of water blocks above the floor. The shore is a slow wave around a circle. */
function waterDepth(dx, dz) {
    const [ox, oz] = [dx - POND.dx, dz - POND.dz];
    const turn = Math.atan2(oz, ox);
    const shore = POND.radius + 0.75 * Math.sin(2 * turn + 0.8) + 0.5 * Math.sin(3 * turn - 1);
    const inside = shore - Math.hypot(ox, oz);
    return inside <= 0 ? 0 : inside < SHALLOWS ? 1 : 2;
}

function digPond(canvas) {
    eachColumn(GARDEN, RIM, ({ x, z, dx, dz }) => {
        const depth = waterDepth(dx, dz);
        if (depth === 0) {
            const isShore = [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([ox, oz]) => waterDepth(dx + ox, dz + oz) > 0);
            canvas.fill([x, GARDEN.ground - 1, z], [x, GARDEN.ground, z], isShore ? SHORE[patch(x, 0, z, SEED, SHORE.length)] : "grass_block");
            return;
        }
        const floor = depth === 2 ? FLOOR.deep : FLOOR.shallow;
        canvas.set(x, GARDEN.ground - depth, z, floor[patch(x, 0, z, SEED + 1, floor.length)]);
        canvas.fill([x, GARDEN.ground - depth + 1, z], [x, GARDEN.ground, z], "water");
    });
}

function layPath(canvas) {
    PATH.forEach(([dx, dz]) => {
        if (waterDepth(dx, dz) === 0 && Math.hypot(dx, dz) <= RIM) {
            canvas.set(GARDEN.x + dx, GARDEN.ground, GARDEN.z + dz, pick(["tuff", "andesite", "mossy_cobblestone", "andesite"], dx, dz, SEED + 2));
        }
    });
}

function layStones(canvas) {
    STONES.forEach(([dx, dz], index) => {
        const [x, y, z] = [GARDEN.x + dx, GARDEN.ground, GARDEN.z + dz];
        const isWet = waterDepth(dx, dz) > 0;
        canvas.fill([x, y - 2, z], [x, y - 1, z], "tuff");
        canvas.set(x, y, z, index % 2 === 1 && isWet ? "polished_andesite_slab[type=bottom,waterlogged=true]" : "polished_andesite");
    });
}

/** The heart of the garden: a small stone light between candles. It bears no writing. */
function raiseIslet(canvas) {
    const [x, y, z] = [GARDEN.x, GARDEN.ground, GARDEN.z];
    ISLET.forEach(([dx, dz]) => {
        canvas.fill([x + dx, y - 2, z + dz], [x + dx, y - 1, z + dz], "tuff");
        canvas.set(x + dx, y, z + dz, "moss_block");
    });
    canvas.set(x + 2, y + 1, z, "tuff_brick_wall");
    canvas.set(x + 2, y + 2, z, "ochre_froglight[axis=y]");
    canvas.set(x + 2, y + 3, z, "tuff_brick_slab");
    canvas.set(x + 2, y + 1, z - 1, "white_candle[candles=3,lit=true]");
    canvas.set(x + 3, y + 1, z, "white_candle[candles=2,lit=true]");
    canvas.set(x + 3, y + 1, z + 1, "lily_of_the_valley");
}

function plantGarden(canvas) {
    const { ground } = GARDEN;
    ROCKS.forEach(([dx, dz], index) => {
        const [x, z] = [GARDEN.x + dx, GARDEN.z + dz];
        canvas.setIfAir(x, ground + 1, z, index % 2 === 0 ? "mossy_cobblestone" : "tuff_slab");
        canvas.setIfAir(x + 1, ground + 1, z, "mossy_cobblestone_slab");
    });
    LOW_LIGHTS.forEach(([dx, dz]) => {
        canvas.set(GARDEN.x + dx, ground + 1, GARDEN.z + dz, "tuff_brick_wall");
        canvas.set(GARDEN.x + dx, ground + 2, GARDEN.z + dz, "lantern");
    });
    BUSHES.forEach(([dx, dz, radius]) => bush(canvas, [GARDEN.x + dx, ground + 1, GARDEN.z + dz], radius, (x, z) => pick(HEDGE, x, z, SEED + 3)));
    eachColumn(GARDEN, RIM, ({ x, z, dx, dz, distance }) => {
        const soil = canvas.get(x, ground, z).name;
        if (!["grass_block", "moss_block"].includes(soil) || !canvas.isAir(x, ground + 1, z)) {
            return;
        }
        const isHedge = distance > RIM - 1.2 && chance(Math.floor(x / 3), Math.floor(z / 3), SEED + 4) < 0.55;
        const nearPath = [...PATH, ...STONES].some(([px, pz]) => Math.max(Math.abs(px - dx), Math.abs(pz - dz)) <= 1);
        if (isHedge && !nearPath) {
            canvas.set(x, ground + 1, z, pick(HEDGE, x, z, SEED + 3));
            return;
        }
        const isView = BENCHES.some((bench) => Math.hypot(bench.dx - dx, bench.dz - dz) < VIEW);
        plant(canvas, [x, ground + 1, z], pick(soil === "moss_block" && !isView && !nearPath ? SHORE_PLANTS : MEADOW, x, z, SEED + 5));
    });
}

function plant(canvas, [x, y, z], name) {
    if (/^(large_fern|tall_grass)$/.test(name ?? "")) {
        canvas.set(x, y, z, `${name}[half=lower]`);
        canvas.setIfAir(x, y + 1, z, `${name}[half=upper]`);
    } else if (name) {
        canvas.set(x, y, z, name);
    }
}
