import { roadCenter } from "../../../../entwurf/src/coast.js";
import { NECK } from "../../../../entwurf/src/plan.js";
import { barrels, bench, woodStack } from "./pieces.js";
import { roadMast } from "./street/masts.js";
import { Yard } from "./places/yard.js";
import { linkToStreet } from "./trails.js";

const LAMPS = { from: -186, to: -296, spacing: 22 };
const COLD_EVERY = 3;
const KERB = [4, 5, 6];
const WAYSTONES = [{ x: -212, side: 1, high: 2 }, { x: -252, side: -1, high: 3 }, { x: -286, side: 1, high: 2 }];
const SHELTER_X = -240;
const SHELTER_ASIDE = 9;

/** The road over the land bridge: few lights, way stones, a wind shelter and a last bench above the sea. */
export function buildNeck(site, lights) {
    const visits = [buildShelter(site, lights), buildLookout(site, lights)];
    let number = 0;
    for (let x = LAMPS.from; x >= LAMPS.to; x -= LAMPS.spacing) {
        number++;
        const side = number % 2 === 0 ? 1 : -1;
        const light = number % COLD_EVERY === 0 ? "soul_lantern" : "lantern";
        besideRoad(site, x, side, (frame) => roadMast(frame, light));
    }
    WAYSTONES.forEach(({ x, side, high }) => besideRoad(site, x, side, (frame) => wayStone(frame, high)));
    return visits.filter(Boolean);
}

/** Tries a few places near x. The front of the frame looks at the road. */
function besideRoad(site, x, side, make) {
    for (const shift of [0, 1, -1, 2, -2, 3, -3]) {
        for (const kerb of KERB) {
            const [placeX, placeZ] = [x + shift, Math.round(roadCenter(x + shift)) + side * kerb];
            const draft = site.draft();
            make(draft.facing(side > 0 ? "north" : "south", [placeX, site.ground(placeX, placeZ), placeZ]));
            const stands = draft.columns().every(([cellX, cellZ]) => site.ground(cellX, cellZ) <= site.ground(placeX, placeZ) + 1);
            if (stands && !site.isRoad(placeX, placeZ) && site.build(draft)) {
                return true;
            }
        }
    }
    return false;
}

function wayStone(frame, high) {
    frame.fill([0, 1, 0], [0, high, 0], "tuff_bricks");
    frame.set(0, high, 0, "chiseled_tuff");
    frame.set(0, high + 1, 0, "stone_brick_slab");
    frame.set(1, 1, 0, "mossy_cobblestone_stairs[facing=west]");
    frame.set(-1, 1, 0, "moss_carpet");
    frame.set(0, 1, 1, "andesite_stairs[facing=north]");
}

function buildShelter(site, lights) {
    for (const [shift, aside] of [[0, 0], [4, 0], [-4, 0], [8, 1], [-8, 1], [0, 2], [12, 2], [-12, 2]]) {
        const x = SHELTER_X + shift;
        const middle = [x, Math.round(roadCenter(x)) + SHELTER_ASIDE + aside];
        const yard = new Yard(site, { name: "wind shelter", middle, half: [3, 3], facing: "north" });
        if (yard.open()) {
            furnishShelter(yard);
            lights.add(middle[0], yard.ground + 3, middle[1]);
            linkToStreet(site, yard.front());
            return yard.close([0, 1]);
        }
    }
    return null;
}

const HALF = 2;

/** Low walls of field stone, a turf roof on beams, open to the road. */
function furnishShelter(yard) {
    yard.floor((x, z) => (z <= 0 && Math.abs(x) <= HALF ? "spruce_planks" : (x + z) % 2 === 0 ? "coarse_dirt" : null));
    yard.put((frame) => {
        for (let x = -HALF - 1; x <= HALF + 1; x++) {
            for (let z = -3; z <= 0; z++) {
                const isWall = Math.abs(x) === HALF + 1 || z === -3;
                if (isWall) {
                    const isHole = z === -3 && x === 0;
                    frame.set(x, 1, z, "mossy_cobblestone");
                    frame.set(x, 2, z, isHole ? "spruce_trapdoor[facing=north,half=top,open=true]" : (x + z) % 3 === 0 ? "cobblestone" : "andesite");
                    frame.set(x, 3, z, "stripped_spruce_log[axis=x]");
                }
                frame.set(x, 4, z, z === 0 ? "spruce_slab" : (x * z) % 2 === 0 ? "moss_block" : "spruce_planks");
                if (z < 0 && z > -3 && Math.abs(x) < HALF + 1) {
                    frame.set(x, 5, z, "moss_carpet");
                }
            }
        }
        frame.fill([-HALF, 3, 0], [HALF, 3, 0], "stripped_spruce_log[axis=x]");
        bench(frame, [0, 0, -2], { half: 1 });
        frame.set(0, 3, -1, "lantern[hanging=true]");
    });
    yard.put((frame) => barrels(frame, [-HALF, 0, -1], { top: "potted_fern" }));
    yard.put((frame) => {
        frame.set(2, 1, 2, "campfire[lit=true]");
        frame.set(3, 1, 2, "cobblestone_slab");
        frame.set(2, 1, 3, "cobblestone_slab");
    });
    yard.put((frame) => woodStack(frame, [-2, 0, 2], { wide: 1, high: 1, roof: false }));
}

const TERRACE = { west: -328, east: -320, north: -84, south: -78 };
const STEPS = { top: -319, north: -82, south: -80 };

/** Steps lead over the last rise to a bench above the open sea. */
function buildLookout(site, lights) {
    const road = site.ground(NECK.lookout, STEPS.north);
    const height = Math.min(...[TERRACE.west, TERRACE.east].map((x) => site.ground(x, STEPS.north)));
    site.flatten(TERRACE, height);
    for (let step = 0; step < height - road; step++) {
        const x = STEPS.top + step;
        for (let z = STEPS.north; z <= STEPS.south; z++) {
            for (let y = road + 1; y < height - step; y++) {
                site.canvas.set(x, y, z, "cobblestone");
            }
            site.canvas.set(x, height - step, z, "cobblestone_stairs[facing=west]");
            site.claim(x, z, 1);
        }
    }
    const middle = (TERRACE.north + TERRACE.south) / 2;
    const seat = site.draft();
    bench(seat.facing("west", [TERRACE.west + 3, height, middle]), [0, 0, 0], { half: 1, wood: "dark_oak" });
    site.build(seat);
    const light = site.draft();
    roadMast(light.facing("south", [TERRACE.west + 3, height, TERRACE.north]), "soul_lantern");
    site.build(light);
    lights.add(TERRACE.west + 3, height + 4, TERRACE.north);
    for (let x = TERRACE.west; x <= TERRACE.east; x++) {
        for (let z = TERRACE.north; z <= TERRACE.south; z++) {
            site.claim(x, z);
        }
    }
    return { name: "lookout at the end of the land bridge", at: [TERRACE.west + 5, height + 1, middle] };
}
