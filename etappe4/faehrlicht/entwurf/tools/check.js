import { buildTown } from "../src/town.js";
import { corners, footprint, overlap } from "../src/houses.js";
import { AREAS, HILL, HOUSES, LEVELS, LIGHTHOUSE, PIER, RESIDENT_SPOTS, SECRETS, WEST_GATE, polar, toPolar } from "../src/plan.js";
import { WalkMap, standingHeight } from "../src/route.js";

const WALKING_BLOCKS_PER_SECOND = 4.317;
const CHUNK = 16;
const LANTERN_STAIRS = 2.6;
const LONGEST_DIRECT_WAY = 220;
const DOOR = { east: [1, 0], south: [0, 1], north: [0, -1] };

const { grid, homes } = buildTown();
const houses = [...HOUSES, ...homes];
const problems = [];

houses.forEach((house, index) => {
    houses.slice(index + 1).forEach((other) => {
        if (house.level === other.level && overlap(footprint(house), footprint(other), 1)) {
            problems.push(`${house.id} stands in ${other.id}`);
        }
    });
    const level = LEVELS[house.level];
    for (const [x, z] of corners(footprint(house))) {
        const { radius } = toPolar(x, z);
        if (radius < level.inner || radius > level.outer) {
            problems.push(`${house.id} leaves its level (${radius.toFixed(1)})`);
        }
    }
});

const walk = new WalkMap(grid);
const start = [PIER.to - 1, LEVELS[0].ground + 1, 0];
const reached = walk.explore(start);

function mustReach(name, x, z, level, reach) {
    const steps = walk.nearest(x, standingHeight({ level }), z, reach);
    if (steps === null) {
        problems.push(`${name} cannot be reached`);
    }
    return steps;
}

for (const house of houses) {
    const box = footprint(house);
    const [dx, dz] = DOOR[house.door ?? "east"];
    const x = dx ? box.east + 1 : house.x;
    const z = dz ? (dz > 0 ? box.south + 1 : box.north - 1) : house.z;
    mustReach(house.id, x, z, house.level, 1);
}
AREAS.forEach((area) => mustReach(area.name, area.x, area.z, area.level, area.radius));
RESIDENT_SPOTS.forEach((spot) => mustReach(spot.name, Math.round(spot.x), Math.round(spot.z), spot.level, 11));
mustReach("Straße hinter dem Westtor", WEST_GATE.x - 12, WEST_GATE.z, 3, 3);
const direct = walk.nearest(HILL.x + 12, HILL.ground + 1, 0, 2);

if (direct === null || direct > LONGEST_DIRECT_WAY) {
    problems.push(`the direct way to the lighthouse takes ${direct} blocks`);
}

/** The first view must stay free: no block between the pier and the lantern room. */
function blockedSight() {
    const eye = [PIER.to, LEVELS[0].ground + 2.6];
    const lantern = [LIGHTHOUSE.x + 9, HILL.ground + LIGHTHOUSE.height + 3];
    for (let x = eye[0]; x > lantern[0]; x -= 0.5) {
        const y = eye[1] + ((lantern[1] - eye[1]) * (x - eye[0])) / (lantern[0] - eye[0]);
        if (grid.get(Math.floor(x), Math.floor(y), 0) !== 0) {
            return true;
        }
    }
    return false;
}
if (blockedSight()) {
    problems.push("the lighthouse is hidden from the pier");
}

function arc(radius, fromAngle, toAngle) {
    return (Math.abs(toAngle - fromAngle) * Math.PI * radius) / 180;
}
const angleOn = (level, z) => (Math.asin(-z / LEVELS[level].street) * 180) / Math.PI;
const tower = LIGHTHOUSE.height * LANTERN_STAIRS;
const windingWay = [
    LEVELS[0].street + PIER.to,
    arc(LEVELS[0].street, 0, angleOn(0, 62)),
    LEVELS[1].inner - LEVELS[0].street + 4,
    arc(LEVELS[1].street, angleOn(1, 62), angleOn(1, -72)),
    LEVELS[2].inner - LEVELS[1].street + 4,
    arc(LEVELS[2].street, angleOn(2, -72), angleOn(2, -14)),
    LEVELS[3].inner - LEVELS[2].street + 8,
    arc(LEVELS[3].street, angleOn(3, -14), 0),
    24,
    tower,
].reduce((sum, part) => sum + part, 0);

const seconds = (blocks) => Math.round(blocks / WALKING_BLOCKS_PER_SECOND);
const sight = PIER.to - LIGHTHOUSE.x;
console.log(JSON.stringify({
    homes: homes.length,
    openHomes: homes.filter((home) => home.open).length,
    homesPerLevel: [1, 2, 3].map((level) => homes.filter((home) => home.level === level).length),
    reachedPlaces: reached,
    directToLighthouse: { blocks: direct, seconds: seconds(direct ?? 0) },
    windingToGallery: { blocks: Math.round(windingWay), seconds: seconds(windingWay) },
    sightToLighthouse: { blocks: sight, chunks: Math.ceil(sight / CHUNK) },
    secrets: SECRETS.length,
    residentSpots: RESIDENT_SPOTS.length,
    townSize: [1, 3].map((level) => Math.round(2 * Math.abs(polar(LEVELS[level].outer, LEVELS[level].reach).z))),
    problems,
}, null, 2));
process.exitCode = problems.length > 0 ? 1 : 0;
