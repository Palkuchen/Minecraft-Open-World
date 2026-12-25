import { footprint, layOutHomes } from "../../entwurf/src/houses.js";
import { AREAS, CRANE, FERRY, HILL, HOUSES, LEVELS, MOLES, MOLE_RADIUS, SHIPYARD, STAIRS, WEST_GATE, polar, stairSpan, toPolar } from "../../entwurf/src/plan.js";

export const BASE = "rohbau";
export const LIFE = "leben";
export const SECRETS = "verstecke";
/** Roof path to the crow's nest and the yard with the singing well. Both lie between houses of other parts. */
export const SECRET_BOXES = [
    { west: -92, east: -50, north: -100, south: -58, bottom: 66, top: 112 },
    { west: -96, east: -66, north: 72, south: 96, bottom: 64, top: 92 },
];
const PLOT_MARGIN = 3;
const CELLAR_DEPTH = 6;
const HOUSE_HEIGHT = 34;
const SKY = 400;

const PART_OF_HOUSE = {
    gasthaus: "gasthaus-garkueche",
    garkueche: "gasthaus-garkueche",
    schmiede: "schmiede-ausruester",
    ausruester: "schmiede-ausruester",
    lotsenhaus: "lotsenhaus-lagerhaus",
    lagerhaus: "lotsenhaus-lagerhaus",
    bootsschuppen: "markt-werft",
};
const PART_OF_AREA = { marktdeck: "markt-werft" };

export const HOMES = layOutHomes();
const SAMPLES = ["haus-24", "haus-9"];
export const SAMPLE_HOMES = HOMES.filter((home) => SAMPLES.includes(home.id));

const box = (part, { west, east, north, south }, bottom, top) => ({ part, west, east, north, south, holds: (x, y, z) => x >= west && x <= east && z >= north && z <= south && y >= bottom && y <= top });
const disc = (part, { x, z }, radius, bottom, top) => ({ part, west: x - radius, east: x + radius, north: z - radius, south: z + radius, holds: (px, y, pz) => Math.hypot(px - x, pz - z) <= radius && y >= bottom && y <= top });
const around = ({ x, z }, dx, dz) => ({ west: x - dx, east: x + dx, north: z - dz, south: z + dz });

/** The ground a house may use: its footprint and the space under its eaves. */
export function plot(house) {
    const { west, east, north, south } = footprint(house);
    return { west: west - PLOT_MARGIN, east: east + PLOT_MARGIN, north: north - PLOT_MARGIN, south: south + PLOT_MARGIN };
}

function walls(part, house) {
    const { ground } = LEVELS[house.level];
    return box(part, footprint(house), ground - CELLAR_DEPTH, ground + HOUSE_HEIGHT);
}

function eaves(part, house) {
    const { ground } = LEVELS[house.level];
    const { west, east, north, south } = footprint(house);
    const distance = (x, z) => Math.max(west - x, x - east, north - z, z - south);
    return { ...box(part, plot(house), ground + 1, ground + HOUSE_HEIGHT), distance };
}

const partOf = (house) => PART_OF_HOUSE[house.id] ?? (SAMPLE_HOMES.includes(house) ? "musterhaus" : "wohnhaeuser");

function flight(stair) {
    const { west, east } = stairSpan(stair);
    const half = stair.halfWidth + 1;
    return box(BASE, { west, east: east + 1, north: stair.z - half, south: stair.z + half }, LEVELS[stair.lower].ground, LEVELS[stair.lower + 1].ground + 5);
}

const deck = LEVELS[0].ground;
const SEABED = 48;
const market = AREAS.find((area) => area.id === "marktdeck");
const vault = polar(70, 27);

/** The first zone that holds a cell owns it. Everything else belongs to the shell. */
const ZONES = [
    ...STAIRS.map(flight),
    ...[...HOUSES, ...HOMES].map((house) => walls(partOf(house), house)),
    ...[...HOUSES, ...HOMES].map((house) => eaves(partOf(house), house)),
    disc("leuchtturm", HILL, 13, HILL.ground - 7, SKY),
    box("laternenplatz", { west: -149, east: -118, north: -20, south: 20 }, LEVELS[2].ground, LEVELS[2].ground + 25),
    box("laternenplatz", { west: -164, east: -149, north: -8, south: 8 }, LEVELS[2].ground - 3, LEVELS[3].ground - 2),
    ...AREAS.map((area) => disc(PART_OF_AREA[area.id] ?? "hoefe-gaerten", area, area.radius + 1, LEVELS[area.level].ground - 3, LEVELS[area.level].ground + 30)),
    box("hoefe-gaerten", { ...around(AREAS.find((area) => area.id === "bugspriet"), 21, 8) }, LEVELS[3].ground - 8, LEVELS[3].ground + 20),
    box("hoefe-gaerten", around(WEST_GATE, 6, 10), LEVELS[3].ground - 2, LEVELS[3].ground + 24),
    box("markt-werft", around(SHIPYARD, SHIPYARD.halfLength + 4, 9), deck - 4, deck + 20),
    box("markt-werft", { ...around(CRANE, 5, 5), east: CRANE.x + 14 }, deck - 1, deck + 22),
    ...MOLES.map((mole) => disc("hafen", rounded(polar(MOLE_RADIUS, mole.to)), 6, 48, deck + 20)),
    box("hafen", around(rounded(vault), 9, 9), 56, deck - 1),
    disc("markt-werft", market, market.radius + 1, SEABED, deck - 4),
    box("markt-werft", around(SHIPYARD, SHIPYARD.halfLength + 4, 9), SEABED, deck - 5),
    box("hafen", around(FERRY, FERRY.halfLength + 4, FERRY.halfWidth + 5), 48, deck + 32),
    { part: "hafen", west: -64, east: 40, north: -64, south: 64, holds: (x, y, z) => toPolar(x, z).radius < LEVELS[0].inner + 2 && y >= 48 && (y > deck || toPolar(x, z).radius < LEVELS[0].inner) },
];

function rounded({ x, z }) {
    return { x: Math.round(x), z: Math.round(z) };
}

const TILE = 16;
const tiles = new Map();

function zonesNear(x, z) {
    const [tileX, tileZ] = [Math.floor(x / TILE), Math.floor(z / TILE)];
    const key = `${tileX},${tileZ}`;
    if (!tiles.has(key)) {
        const [west, north] = [tileX * TILE, tileZ * TILE];
        tiles.set(key, ZONES.filter((zone) => zone.west <= west + TILE && zone.east >= west && zone.north <= north + TILE && zone.south >= north));
    }
    return tiles.get(key);
}

/** Between two houses the nearer one owns the ground. */
export function ownerAt(x, y, z) {
    const near = zonesNear(x, z);
    const first = near.find((zone) => zone.holds(x, y, z));
    if (!first?.distance) {
        return first?.part ?? BASE;
    }
    const nearest = near.filter((zone) => zone.distance && zone.holds(x, y, z)).reduce((a, b) => (b.distance(x, z) < a.distance(x, z) ? b : a));
    return nearest.part;
}

/** The boxes around everything a part owns, for pictures and checks. */
export function areasOf(part) {
    if (part === SECRETS) {
        return SECRET_BOXES;
    }
    return ZONES.filter((zone) => zone.part === part).map(({ west, east, north, south }) => ({ west: Math.floor(west), east: Math.ceil(east), north: Math.floor(north), south: Math.ceil(south) }));
}
