import { bush, clear, eachColumn, gardenLamp, pick, site } from "./ground.js";
import { buildArbor } from "./arbor.js";
import { buildLane, buildScoreFrame } from "./skittle-lane.js";

const GARDEN = site("kegelgarten");
const RIM = 10.9;
const LANES = [
    { dz: -7, floor: "spruce_planks", inlay: "dark_oak_planks", pin: "candle" },
    { dz: -3, floor: "oak_planks", inlay: "spruce_planks", pin: "rod" },
    { dz: 1, floor: "stripped_spruce_log[axis=x]", inlay: "stripped_oak_log[axis=x]", pin: "post" },
];
const WEST = -6;
const EAST = 7;
const HEDGE = ["azalea_leaves", "oak_leaves", "flowering_azalea_leaves"];
const FLOWERS = ["oxeye_daisy", "cornflower", "fern", "pink_tulip", "short_grass", "allium", "oxeye_daisy"];
const PLANT_SEED = 53;
const WALK = { from: 4, to: 9 };
const WAYS_IN = [{ dx: 0.83, dz: 0.55 }, { dx: -0.12, dz: 1 }, { dx: 1, dz: -0.1 }];
const WAY_HALF = 2.2;

export function buildSkittleGarden(canvas) {
    const { x, z, ground } = GARDEN;
    clear(canvas, GARDEN, RIM);
    layFloor(canvas);
    plantHedge(canvas);
    LANES.forEach((lane) => buildLane(canvas, [x, ground, z + lane.dz], { ...lane, west: WEST, east: EAST - 1 }));
    buildArbor(canvas, [x - 3, ground, z + 6]);
    buildScoreFrame(canvas.facing("west", [x + 8, ground, z - 4]));
    plantBeds(canvas);
    [[9, 3], [WEST - 3, -3]].forEach(([dx, dz]) => gardenLamp(canvas, [x + dx, ground, z + dz], "x"));
    gardenLamp(canvas, [x + 3, ground, z + 9], "x");
    const feet = ground + 1;
    return [
        { name: "skittle garden, middle", at: [x + 2, feet, z + 6] },
        { name: "skittle garden, throwing line", at: [x + 7, feet, z - 2] },
        { name: "skittle garden, way in from the street", at: [x + 8, feet, z + 5] },
        { name: "skittle garden, arbor", at: [x - 2, feet, z + 5] },
        { name: "skittle garden, meeting point", at: [x - 2, feet, z + 10] },
    ];
}

const isWay = (dx, dz) => WAYS_IN.some((way) => dx * way.dx + dz * way.dz > 6 && Math.abs(dx * way.dz - dz * way.dx) <= WAY_HALF);

function layFloor(canvas) {
    eachColumn(GARDEN, RIM, ({ x, z, dx, dz }) => {
        const isThrowing = dx >= EAST && dz < WALK.from;
        const isWalk = dz >= WALK.from && dz <= WALK.to && Math.abs(dx) <= 8;
        if (isThrowing || isWalk || isWay(dx, dz)) {
            canvas.set(x, GARDEN.ground, z, pick(["polished_andesite", "stone_bricks", "stone_bricks", "polished_tuff"], x, z, PLANT_SEED + 1));
        }
    });
}

/** A low hedge around the garden with three gaps for the ways in. */
function plantHedge(canvas) {
    eachColumn(GARDEN, RIM, ({ x, z, dx, dz, distance }) => {
        if (distance > RIM - 1.3 && !isWay(dx, dz)) {
            canvas.set(x, GARDEN.ground, z, "moss_block");
            canvas.setIfAir(x, GARDEN.ground + 1, z, pick(HEDGE, Math.floor(x / 2), Math.floor(z / 2), PLANT_SEED));
        }
    });
}

/** Flowers fill the corners between the lanes and the hedge. */
function plantBeds(canvas) {
    const { ground } = GARDEN;
    eachColumn(GARDEN, RIM, ({ x, z, dz }) => {
        const isBed = canvas.get(x, ground, z).name === "grass_block" && canvas.isAir(x, ground + 1, z);
        if (isBed && dz < WALK.from) {
            canvas.set(x, ground, z, "moss_block");
        }
        if (isBed) {
            canvas.set(x, ground + 1, z, pick(FLOWERS, x, z, PLANT_SEED + 2));
        }
    });
    bush(canvas, [GARDEN.x - 9, ground + 1, GARDEN.z + 2], 1.6, "azalea_leaves");
    bush(canvas, [GARDEN.x + 4, ground + 1, GARDEN.z - 9], 1.4, "flowering_azalea_leaves");
}
