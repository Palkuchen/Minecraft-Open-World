import { LEVELS, polar, toPolar } from "../../../../../entwurf/src/plan.js";
import { pickAt } from "../random.js";
import { bench, bowShrine, cairn, flowerBoat, flowerTub } from "../pieces.js";

const RADIUS = 5.4;
const RIM = 4.4;
const OUT = 2.5;
const MASONRY = ["stone_bricks", "stone_bricks", "andesite", "tuff_bricks", "mossy_stone_bricks"];
const FLOOR = ["polished_andesite", "stone_bricks", "tuff_bricks", "andesite"];
const FOOTING = 12;

/** What stands on each terrace. The frame looks back to the street, so negative z leads out to the sea. */
const ENDS = [
    { level: 1, side: 1, name: "north end of the lower street", furnish: benchAndTubs },
    { level: 1, side: -1, name: "south end of the lower street", furnish: boatGarden },
    { level: 2, side: 1, name: "north end of the middle street", furnish: shrine },
    { level: 2, side: -1, name: "south end of the middle street", furnish: benchAndTubs },
    { level: 3, side: 1, name: "north end of the upper street", furnish: boatGarden },
    { level: 3, side: -1, name: "south end of the upper street", furnish: shrine },
];

/** Every street of the three upper levels ends on a small round terrace above the slope. */
export function buildStreetEnds(site, lights) {
    return ENDS.map((end) => buildEnd(site, lights, end));
}

function buildEnd(site, lights, { level, side, name, furnish }) {
    const { street, reach, ground } = LEVELS[level];
    const edge = polar(street, side * reach);
    const turn = (reach * Math.PI) / 180;
    const middle = { x: Math.round(edge.x + Math.sin(turn) * OUT), z: Math.round(edge.z - side * Math.cos(turn) * OUT) };
    layTerrace(site, middle, ground, { level, side });
    const draft = site.draft();
    furnish(draft.facing("west", [middle.x, ground, middle.z]));
    site.build(draft, { force: true });
    lights.add(middle.x + 2, ground + 3, middle.z);
    return { name, at: [middle.x - 2, ground + 1, middle.z] };
}

function layTerrace(site, { x, z }, ground, { level, side }) {
    const { reach } = LEVELS[level];
    const reachCells = Math.ceil(RADIUS);
    for (let dx = -reachCells; dx <= reachCells; dx++) {
        for (let dz = -reachCells; dz <= reachCells; dz++) {
            const [cellX, cellZ] = [x + dx, z + dz];
            const distance = Math.hypot(dx, dz);
            const { angle } = toPolar(cellX, cellZ);
            if (distance > RADIUS || !site.owns(cellX, cellZ) || angle * side < reach) {
                continue;
            }
            const natural = site.ground(cellX, cellZ);
            if (natural > ground) {
                site.canvas.fill([cellX, ground + 1, cellZ], [cellX, natural, cellZ], "air");
            }
            for (let y = Math.max(natural + 1, ground - FOOTING); y < ground; y++) {
                site.canvas.set(cellX, y, cellZ, pickAt(MASONRY, cellX + y * 7, cellZ, 751));
            }
            if (site.canvas.allows(cellX, ground, cellZ)) {
                site.canvas.set(cellX, ground, cellZ, distance > RIM ? "polished_andesite" : pickAt(FLOOR, cellX >> 1, cellZ >> 1, 752));
            }
            site.heights.set(`${cellX},${cellZ}`, ground);
            if (distance > RIM && Math.abs(angle) > reach + 1.2 && site.canvas.isAir(cellX, ground + 1, cellZ)) {
                site.canvas.set(cellX, ground + 1, cellZ, "stone_brick_wall");
            }
            site.claim(cellX, cellZ);
        }
    }
}

function benchAndTubs(frame) {
    bench(frame.facing("north", [0, 0, -1]), [0, 0, 0], { half: 1 });
    flowerTub(frame, [-3, 0, 0]);
    lampAtRim(frame, 3);
}

function boatGarden(frame) {
    flowerBoat(frame, [0, 0, -2]);
    lampAtRim(frame, -3);
}

function shrine(frame) {
    bowShrine(frame, [0, 0, -2]);
    cairn(frame, [3, 0, 0]);
}

function lampAtRim(frame, x) {
    frame.set(x, 1, -1, "polished_tuff");
    frame.set(x, 2, -1, "polished_tuff_wall");
    frame.set(x, 3, -1, "lantern");
}
