import { footprint } from "../../../entwurf/src/houses.js";
import { HILL, HOUSES, LEVELS, NECK, PIER, RESIDENT_SPOTS } from "../../../entwurf/src/plan.js";
import { HOMES } from "../zones.js";
import { WalkMap } from "./walk-map.js";

const OUT = { east: [1, 0], south: [0, 1], north: [0, -1] };
const PLACE_REACH = 9;
/** Start here as long as the pier is not built. */
const QUAY = -76;

export function checkWays(world, visits) {
    const walk = new WalkMap(world);
    const deck = LEVELS[0].ground;
    walk.explore([world.at(PIER.to - 1, deck, 0).name === "air" ? QUAY : PIER.to - 1, deck + 1, 0]);
    const missing = [];
    const want = (name, x, y, z, reach) => {
        if (!walk.reaches(Math.round(x), y, Math.round(z), reach)) {
            missing.push([[Math.round(x), y, Math.round(z)], name]);
        }
    };
    for (const house of [...HOUSES, ...HOMES]) {
        const box = footprint(house);
        const [dx, dz] = OUT[house.door ?? "east"];
        const [x, z] = [dx ? box.east + 1 : house.x, dz ? (dz > 0 ? box.south + 1 : box.north - 1) : house.z];
        want(`door of ${house.id}`, x, LEVELS[house.level].ground + 1, z, 2);
    }
    visits.forEach(({ name, at }) => want(name, ...at, 0));
    RESIDENT_SPOTS.forEach((spot) => want(spot.name, spot.x, LEVELS[spot.level].ground + 1, spot.z, PLACE_REACH));
    want("foot of the lighthouse", HILL.x + 14, HILL.ground + 1, 0, 2);
    want("road to the landscape", NECK.seam, NECK.ground + 1, NECK.z, 14);
    return [["cannot be reached without jumping", missing]];
}
