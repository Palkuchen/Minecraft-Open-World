import { dryingGreen, flowerGarden, henYard, netYard, orchard, sittingPlace, vegetableGarden, woodYard } from "./kinds.js";
import { linkToStreet } from "../trails.js";
import { Yard } from "./yard.js";

const PLACES = [
    { kind: flowerGarden, name: "flower garden north of the steps", middle: [-106, -9], half: [8, 2], seed: 1 },
    { kind: flowerGarden, name: "flower garden south of the steps", middle: [-107, 9], half: [7, 2], seed: 2 },
    { kind: woodYard, name: "wood yard in the lower town", middle: [-44, -103], half: [5, 3], seed: 3, facing: "south" },
    { kind: orchard, name: "orchard in the lower town", middle: [-45, 102], half: [6, 4], seed: 4, facing: "north" },
    { kind: netYard, name: "net yard", middle: [-39, 91], half: [3, 2], seed: 5, facing: "north" },
    { kind: sittingPlace, name: "seat under the rope steps", middle: [-95, 63], half: [2, 2], seed: 6 },
    { kind: vegetableGarden, name: "north vegetable garden", middle: [-122, -75], half: [6, 4], seed: 7, facing: "north" },
    { kind: henYard, name: "north hen yard", middle: [-101, -106], half: [4, 3], seed: 8, facing: "north" },
    { kind: dryingGreen, name: "drying green", middle: [-92, -113], half: [4, 2], seed: 9 },
    { kind: vegetableGarden, name: "south vegetable garden", middle: [-103, 94], half: [6, 4], seed: 10, facing: "north" },
    { kind: sittingPlace, name: "seat at the skittle garden", middle: [-130, 65], half: [3, 2], seed: 11, facing: "south" },
    { kind: henYard, name: "south hen yard", middle: [-67, 129], half: [4, 3], seed: 12, facing: "north" },
    { kind: orchard, name: "orchard behind the lantern pond", middle: [-168, 55], half: [6, 4], seed: 13, facing: "north" },
    { kind: sittingPlace, name: "seat at the west gate", middle: [-152, -76], half: [3, 2], seed: 14, facing: "south" },
    { kind: woodYard, name: "wood yard at the west gate", middle: [-152, -94], half: [4, 3], seed: 15, facing: "east" },
    { kind: dryingGreen, name: "upper drying green", middle: [-143, -107], half: [4, 2], seed: 16 },
    { kind: vegetableGarden, name: "upper vegetable garden", middle: [-133, -119], half: [4, 3], seed: 17, facing: "south" },
    { kind: henYard, name: "upper hen yard", middle: [-108, -141], half: [4, 3], seed: 18, facing: "south" },
    { kind: vegetableGarden, name: "upper south garden", middle: [-112, 139], half: [5, 3], seed: 19, facing: "north" },
    { kind: sittingPlace, name: "seat above the south wood", middle: [-154, 91], half: [3, 2], seed: 20, facing: "north" },
    { kind: woodYard, name: "southern wood yard", middle: [-87, 150], half: [5, 3], seed: 21, facing: "north" },
];

/** Fills the empty meadows between houses and walls with small places of everyday life. */
export function buildPlaces(site, tools) {
    const opened = PLACES.map(({ kind, seed, ...plan }) => {
        const yard = new Yard(site, plan);
        return { yard, visit: yard.open() ? kind(yard, seed, tools) : null };
    });
    const built = opened.filter(({ visit }) => visit);
    built.forEach(({ yard }) => linkToStreet(site, yard.front()));
    return built.map(({ visit }) => visit);
}
