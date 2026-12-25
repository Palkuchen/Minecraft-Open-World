export const SEA_LEVEL = 62;
export const GROUND_PADDING = 1;
const DEGREES = 180 / Math.PI;

export const BOUNDS = { west: -340, east: 84, north: -216, south: 216, bottom: 46, top: 152 };

export const LEVELS = [
    { id: "kai", name: "Hafenkai", inner: 62, outer: 86, ground: 64, reach: 72, street: 74 },
    { id: "unterstadt", name: "Unterstadt", inner: 86, outer: 118, ground: 70, reach: 70, street: 91 },
    { id: "mittelstadt", name: "Mittelstadt", inner: 118, outer: 152, ground: 77, reach: 66, street: 123 },
    { id: "oberstadt", name: "Oberstadt", inner: 152, outer: 184, ground: 85, reach: 62, street: 156.5 },
];
export const STREET_HALF_WIDTH = 3;

export const HILL = { x: -180, z: 0, radius: 20, ground: 94 };
export const LIGHTHOUSE = { x: -180, z: 0, foot: 7.5, top: 5, height: 36, rooms: 5 };
export const PIER = { from: -64, to: -10, halfWidth: 2 };
export const FERRY = { x: 7, z: 0, halfLength: 15, halfWidth: 5 };
export const SQUARE = { halfWidth: 20 };
export const HARBOUR_COAST = { x: -10, straight: 90, bend: 0.35 };
export const ISLAND = { x: -105, halfLength: 150, halfWidth: 196 };
/** The land bridge to the landscape. West of `seam` the landscape takes over and replaces the rounded tip. */
export const NECK = { z: -80, halfWidth: 31, west: -330, seam: -300, lookout: -314, ground: 76, roadBend: 9 };
export const SEA_STACKS = [
    { x: -214, z: 132, radius: 7, top: 76 },
    { x: -230, z: 118, radius: 4, top: 69 },
    { x: -128, z: -203, radius: 6, top: 74 },
    { x: -268, z: -24, radius: 5, top: 71 },
];
export const LAND_GATE = { x: -146, z: 0 };

/** Angle 0 points west to the lighthouse, positive angles turn north. */
export function polar(radius, angle) {
    return { x: -radius * Math.cos(angle / DEGREES), z: -radius * Math.sin(angle / DEGREES) };
}

export function toPolar(x, z) {
    return { radius: Math.hypot(x, z), angle: Math.atan2(-z, -x) * DEGREES };
}

/** Each flight climbs west out of the lower level. `z` is its middle. */
export const STAIRS = [
    { id: "hafentreppe", lower: 0, z: 0, halfWidth: 4 },
    { id: "nordstiege", lower: 0, z: -66, halfWidth: 2 },
    { id: "suedstiege", lower: 0, z: 62, halfWidth: 2 },
    { id: "platztreppe", lower: 1, z: 0, halfWidth: 4 },
    { id: "seilerstiege", lower: 1, z: 57, halfWidth: 2 },
    { id: "gartenstiege", lower: 1, z: -72, halfWidth: 2 },
    { id: "tortreppe-nord", lower: 2, z: -14, halfWidth: 2 },
    { id: "tortreppe-sued", lower: 2, z: 14, halfWidth: 2 },
    { id: "oberstiege-nord", lower: 2, z: -61, halfWidth: 2 },
    { id: "oberstiege-sued", lower: 2, z: 104, halfWidth: 2 },
];

/** From the last flat block above to the first flat block below. */
export function stairSpan({ lower, z, halfWidth }) {
    const upper = LEVELS[lower + 1];
    const far = Math.abs(z) + halfWidth;
    const near = Math.max(0, Math.abs(z) - halfWidth);
    const rise = upper.ground - LEVELS[lower].ground;
    return {
        west: -Math.ceil(Math.sqrt(upper.inner ** 2 - near ** 2)) - 1,
        east: -Math.floor(Math.sqrt(upper.inner ** 2 - far ** 2)) + rise,
    };
}

function at(radius, angle) {
    const { x, z } = polar(radius, angle);
    return { x: Math.round(x), z: Math.round(z) };
}

/** `wide` runs along z, `deep` along x. Doors look at the harbour unless `door` says otherwise. */
export const HOUSES = [
    { id: "gasthaus", name: "Gasthaus Zum trockenen Anker", level: 1, ...at(105, 15), wide: 25, deep: 15, floors: 2, roof: "hull", style: 1 },
    { id: "garkueche", name: "Garküche", level: 1, ...at(104, 29), wide: 13, deep: 13, floors: 1, roof: "hull", style: 0 },
    { id: "schmiede", name: "Schmiede", level: 1, ...at(104, -13.5), wide: 17, deep: 13, floors: 1, roof: "gable", style: 3 },
    { id: "ausruester", name: "Ausrüster", level: 1, ...at(104, -25), wide: 13, deep: 13, floors: 2, roof: "hull", style: 2 },
    { id: "lotsenhaus", name: "Lotsenhaus", level: 2, ...at(139, 15.5), wide: 21, deep: 15, floors: 2, roof: "hull", style: 2 },
    { id: "lagerhaus", name: "Lagerhaus", level: 2, ...at(139, -15), wide: 19, deep: 15, floors: 2, roof: "gable", style: 1 },
    { id: "bootsschuppen", name: "Werfthalle", level: 0, ...at(78, 43), wide: 13, deep: 11, floors: 1, roof: "gable", style: 3 },
];

export const AREAS = [
    { id: "marktdeck", name: "Marktdeck", level: 0, ...at(60, -30), radius: 15 },
    { id: "uebungshof", name: "Übungshof", level: 2, ...at(139, -34), radius: 12 },
    { id: "kegelgarten", name: "Kegelgarten", level: 2, ...at(139, 40), radius: 10 },
    { id: "lichterteich", name: "Lichterteich", level: 3, ...at(171, -25), radius: 11 },
    { id: "bugspriet", name: "Bugspriet", level: 3, ...at(156, -52), radius: 6 },
];

export const WEST_GATE = { name: "Westtor", ...at(183, 27), level: 3 };
export const SHIPYARD = { name: "Werft", ...at(62, 43), halfLength: 13, halfWidth: 4.5 };
export const CRANE = at(66, 17);
export const FISHING_PIER = { angle: -58, from: 64, to: 34, halfWidth: 1 };
export const MOLES = [
    { from: 70, to: 118 },
    { from: -70, to: -110 },
];
export const MOLE_RADIUS = 72;
export const MOLE_HALF_WIDTH = 2.6;

/** Small finds, each with the point where a player notices it. */
export const SECRETS = [
    { id: 1, name: "Bootskeller unter der Kaimauer", ...at(84, 27), level: 0 },
    { id: 2, name: "Dachpfad zum Krähennest", ...at(105, 47), level: 1 },
    { id: 3, name: "Hinterhof mit dem singenden Brunnen", ...at(113, -44), level: 1 },
    { id: 4, name: "Kartenkammer im Lotsenhaus", ...at(146, 15.5), level: 2 },
    { id: 5, name: "Gewölbe hinter dem Torbogen", ...at(150, -4), level: 2 },
    { id: 6, name: "Linsenkammer im Leuchtturm", x: -180, z: 5, level: 3 },
    { id: 7, name: "Flaschenpost am Molenkopf", ...at(72, 114), level: 0 },
    { id: 8, name: "Schaukel unter dem Bugspriet", ...at(150, -52), level: 2 },
];

/** Places where residents could stand, work or meet later. */
export const RESIDENT_SPOTS = [
    { kind: "arbeit", name: "Fährmann", x: -16, z: 0, level: 0 },
    { kind: "arbeit", name: "Kranmeisterin", ...at(69, 13), level: 0 },
    { kind: "arbeit", name: "Fischhandel", ...at(55, -37), level: 0 },
    { kind: "arbeit", name: "Obststand", ...at(64, -23), level: 0 },
    { kind: "arbeit", name: "Bootsbauer", ...at(70, 36), level: 0 },
    { kind: "arbeit", name: "Anglerin", ...at(38, -58), level: 0 },
    { kind: "arbeit", name: "Wirt", ...at(105, 15), level: 1 },
    { kind: "arbeit", name: "Köchin", ...at(104, 29), level: 1 },
    { kind: "arbeit", name: "Schmied", ...at(97, -13.5), level: 1 },
    { kind: "arbeit", name: "Ausrüsterin", ...at(104, -25), level: 1 },
    { kind: "arbeit", name: "Lotsin", ...at(139, 15.5), level: 2 },
    { kind: "arbeit", name: "Lagermeister", ...at(139, -15), level: 2 },
    { kind: "arbeit", name: "Übungsleiter", ...at(130, -34), level: 2 },
    { kind: "arbeit", name: "Torwache", ...at(178, 25), level: 3 },
    { kind: "arbeit", name: "Leuchtturmwärterin", x: -170, z: 5, level: 3 },
    { kind: "treff", name: "Bank am Pier", ...at(70, -6), level: 0 },
    { kind: "treff", name: "Terrasse am Gasthaus", ...at(95, 11), level: 1 },
    { kind: "treff", name: "Brunnen", x: -130, z: 9, level: 2 },
    { kind: "treff", name: "Aushang", x: -138, z: -15, level: 2 },
    { kind: "treff", name: "Kegelbahn", ...at(134, 36), level: 2 },
    { kind: "treff", name: "Ufer am Lichterteich", ...at(161, -28), level: 3 },
    { kind: "treff", name: "Aussicht am Bugspriet", ...at(160, -50), level: 3 },
];

export const VIEWS = [
    { name: "Ankunft", eye: [-7, 66.8, 0.5], target: [-120, 86, 0.5] },
    { name: "Von oben", eye: [58, 178, 128], target: [-112, 66, -6] },
    { name: "Marktdeck", eye: [-35, 68.5, 25], target: [-62, 67, 32] },
    { name: "Werft", eye: [-24, 73, -18], target: [-56, 67, -48] },
    { name: "Unterstadt", eye: [-90, 73, 24], target: [-92, 75, -40] },
    { name: "Laternenplatz", eye: [-116, 80.5, 0.5], target: [-156, 90, 0.5] },
    { name: "Übungshof", eye: [-102, 86, 62], target: [-124, 77, 84] },
    { name: "Lichterteich", eye: [-139, 90, 62], target: [-160, 84, 76] },
    { name: "Westtor", eye: [-141, 88, -83], target: [-168, 91, -83] },
    { name: "Steilküste", eye: [-262, 84, 128], target: [-190, 70, 20] },
    { name: "Übergang ins Land", eye: [-228, 122, -28], target: [-300, 74, -84] },
    { name: "Stadtmauer", eye: [-62, 67, -36], target: [-87, 68, -8] },
    { name: "Vom Leuchtturm", eye: [-171.2, 133, 0.5], target: [-70, 74, 0.5] },
];
