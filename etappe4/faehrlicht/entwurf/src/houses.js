import { M } from "./materials.js";
import { chance } from "./noise.js";
import { AREAS, HILL, HOUSES, LEVELS, SHIPYARD, SQUARE, STAIRS, WEST_GATE, polar, stairSpan, toPolar } from "./plan.js";

const STYLES = [
    { wall: M.plaster, frame: M.frame, roof: M.roofOrange },
    { wall: M.plasterWarm, frame: M.frameDark, roof: M.roofDark },
    { wall: M.plasterCool, frame: M.frame, roof: M.roofBrown },
    { wall: M.plasterOchre, frame: M.frameDark, roof: M.roofSlate },
];
const FLOOR_HEIGHT = 4;
const HULL_ROUNDNESS = 2.2;
const HULL_TAPER = 4;
const HOUSE_GAP = 4;
const AXIS_HALF_WIDTH = 6;
const STAIR_LANDING = 3;
const TURN_ANGLE = 42;
const FRONT_YARD = 2;
const MIN_WIDTH = 9;
const WIDTHS = 3;
const RING_MARGIN = 2;
const ANGLE_STEP = 0.5;
const CLOSED_SHARE = 0.72;

export function footprint(house) {
    const [halfX, halfZ] = [(house.deep - 1) / 2, (house.wide - 1) / 2];
    return { west: house.x - halfX, east: house.x + halfX, north: house.z - halfZ, south: house.z + halfZ };
}

export function overlap(a, b, gap = 0) {
    return a.west - gap <= b.east && b.west - gap <= a.east && a.north - gap <= b.south && b.north - gap <= a.south;
}

export function corners({ west, east, north, south }) {
    return [[west, north], [west, south], [east, north], [east, south]];
}

function circleBox({ x, z }, radius) {
    return { west: x - radius, east: x + radius, north: z - radius, south: z + radius };
}

function reserved() {
    const stairs = STAIRS.map((stair) => {
        const { west, east } = stairSpan(stair);
        const half = stair.halfWidth + 1;
        return { west: west - STAIR_LANDING, east: east + STAIR_LANDING, north: stair.z - half, south: stair.z + half };
    });
    const areas = AREAS.map((area) => circleBox(area, area.radius));
    const landmarks = [
        { west: HILL.x, east: 0, north: -AXIS_HALF_WIDTH, south: AXIS_HALF_WIDTH },
        circleBox(HILL, HILL.radius),
        circleBox(WEST_GATE, 9),
        { west: SHIPYARD.x - 18, east: SHIPYARD.x + 18, north: SHIPYARD.z - 8, south: SHIPYARD.z + 8 },
        { west: -152, east: -118, north: -SQUARE.halfWidth, south: SQUARE.halfWidth },
        { west: WEST_GATE.x, east: WEST_GATE.x + 26, north: WEST_GATE.z - 3, south: WEST_GATE.z + 3 },
    ];
    return [...stairs, ...areas, ...landmarks];
}

function fits(house, taken) {
    const level = LEVELS[house.level];
    const box = footprint(house);
    const inside = corners(box).every(([x, z]) => {
        const { radius, angle } = toPolar(x, z);
        return radius >= level.street + 3 + FRONT_YARD && radius <= level.outer - RING_MARGIN && Math.abs(angle) <= level.reach - 1;
    });
    return inside && !taken.some((other) => overlap(box, other, HOUSE_GAP - 2));
}

/** Fills the free places along the streets with homes. The same plan always gives the same homes. */
export function layOutHomes() {
    const taken = [...reserved(), ...HOUSES.map(footprint)];
    const homes = [];
    for (const [index, level] of LEVELS.entries()) {
        if (index === 0) {
            continue;
        }
        for (const depth of [12, 23]) {
            for (let step = 0; step <= level.reach / ANGLE_STEP; step++) {
                for (const side of [1, -1]) {
                    const home = homeAt(index, level.street + depth, side * step * ANGLE_STEP);
                    if (fits(home, taken)) {
                        taken.push(footprint(home));
                        homes.push({ ...home, id: `haus-${homes.length + 1}` });
                    }
                }
            }
        }
    }
    return homes;
}

function homeAt(level, radius, angle) {
    const place = polar(radius, angle);
    const [x, z] = [Math.round(place.x), Math.round(place.z)];
    const turned = Math.abs(angle) > TURN_ANGLE;
    const wide = MIN_WIDTH + 2 * Math.floor(chance(x, z, 21) * WIDTHS);
    const deep = 9;
    const bay = angle > 0 ? "south" : "north";
    return {
        level,
        x,
        z,
        wide: turned ? deep : wide,
        deep: turned ? wide : deep,
        door: turned ? bay : "east",
        floors: chance(x, z, 22) < 0.45 ? 2 : 1,
        roof: chance(x, z, 23) < 0.62 ? "hull" : "gable",
        style: Math.floor(chance(x, z, 24) * STYLES.length),
        open: chance(x, z, 25) > CLOSED_SHARE,
    };
}

export function buildHouse(grid, house) {
    const style = STYLES[house.style];
    const ground = LEVELS[house.level].ground;
    const box = footprint(house);
    const eaves = ground + house.floors * FLOOR_HEIGHT + 1;
    grid.fill(box.west, ground, box.north, box.east, ground, box.south, M.stone);
    buildWalls(grid, box, ground, eaves, style);
    const roof = house.roof === "hull" ? buildHullRoof : buildGableRoof;
    roof(grid, house, box, eaves, style);
    buildDoor(grid, house, box, ground);
    buildChimney(grid, box, eaves);
}

function buildWalls(grid, box, ground, eaves, style) {
    for (let y = ground + 1; y <= eaves; y++) {
        const height = (y - ground - 1) % FLOOR_HEIGHT;
        const beam = y === eaves || (height === 0 && y > ground + 1);
        for (let x = box.west; x <= box.east; x++) {
            for (let z = box.north; z <= box.south; z++) {
                const onX = x === box.west || x === box.east;
                const onZ = z === box.north || z === box.south;
                if (!onX && !onZ) {
                    grid.set(x, y, z, M.frameDark);
                    continue;
                }
                const along = onX ? z - box.north : x - box.west;
                const length = onX ? box.south - box.north : box.east - box.west;
                const post = (onX && onZ) || (length > 12 && along === length / 2);
                const window = (height === 1 || height === 2) && along % 3 === 2 && along < length - 1;
                let material = style.wall;
                if (y === ground + 1) {
                    material = M.stone;
                } else if (post || beam) {
                    material = style.frame;
                } else if (window) {
                    material = chance(x, z, 31) < 0.7 ? M.glow : M.windowDark;
                }
                grid.set(x, y, z, material);
            }
        }
    }
}

/** An upturned boat: rounded to the sides, pointed at both ends, with a keel on top. */
function buildHullRoof(grid, house, box, eaves, style) {
    const alongZ = box.south - box.north >= box.east - box.west;
    const halfLength = (alongZ ? box.south - box.north : box.east - box.west) / 2 + 3;
    const halfWidth = (alongZ ? box.east - box.west : box.south - box.north) / 2 + 1.5;
    const height = halfWidth * 0.95;
    const place = (along, across) => (alongZ ? [house.x + across, house.z + along] : [house.x + along, house.z + across]);
    for (let along = -halfLength; along <= halfLength; along++) {
        const width = halfWidth * Math.sqrt(Math.max(0, 1 - (along / halfLength) ** HULL_TAPER)) + 0.35;
        for (let across = -Math.ceil(halfWidth); across <= Math.ceil(halfWidth); across++) {
            const part = Math.abs(across) / width;
            if (part > 1) {
                continue;
            }
            const top = Math.round(height * Math.sqrt(1 - part ** HULL_ROUNDNESS));
            const [x, z] = place(along, across);
            const overhang = Math.abs(along) > halfLength - 3 || Math.abs(across) > halfWidth - 1.5;
            for (let y = overhang ? Math.max(0, top - 2) : 0; y <= top; y++) {
                grid.set(x, eaves + y, z, y % 3 === 1 ? M.deckDark : style.roof);
            }
        }
    }
    const ridge = eaves + Math.round(height) + 1;
    for (let along = -halfLength; along <= halfLength; along++) {
        const [x, z] = place(along, 0);
        grid.set(x, ridge, z, M.keel);
        if (Math.abs(along) >= halfLength - 1) {
            grid.fill(x, ridge - 3, z, x, ridge + 1, z, M.keel);
        }
    }
}

function buildGableRoof(grid, house, box, eaves, style) {
    const alongZ = box.south - box.north >= box.east - box.west;
    const half = (alongZ ? box.east - box.west : box.south - box.north) / 2 + 1;
    for (let across = -half; across <= half; across++) {
        const top = eaves + Math.round((half - Math.abs(across)) * 0.95);
        const [from, to] = alongZ ? [box.north - 1, box.south + 1] : [box.west - 1, box.east + 1];
        for (let along = from; along <= to; along++) {
            const [x, z] = alongZ ? [house.x + across, along] : [along, house.z + across];
            const rim = along === from || along === to;
            if (!rim) {
                grid.fill(x, eaves, z, x, top, z, along === from + 1 || along === to - 1 ? style.wall : M.frameDark);
            }
            grid.set(x, top, z, rim ? style.frame : style.roof);
            grid.set(x, top + 1, z, across === 0 ? style.frame : rim ? style.frame : style.roof);
        }
    }
}

function buildDoor(grid, house, box, ground) {
    const [x, z, dx, dz] = {
        east: [box.east, house.z, 1, 0],
        south: [house.x, box.south, 0, 1],
        north: [house.x, box.north, 0, -1],
    }[house.door ?? "east"];
    grid.fill(x, ground + 1, z, x, ground + 3, z, M.door);
    grid.set(x + dx, ground + 4, z + dz, M.frame);
    for (const side of [-2, 2]) {
        const [plantX, plantZ] = [x + dx + side * Math.abs(dz), z + dz + side * Math.abs(dx)];
        grid.setIfAir(plantX, ground + 1, plantZ, M.bush);
    }
    grid.setIfAir(x + dx + Math.abs(dz), ground + 3, z + dz + Math.abs(dx), M.lamp);
}

function buildChimney(grid, box, eaves) {
    const [x, z] = [box.west + 2, box.north + 2];
    grid.fill(x, eaves, z, x, eaves + 8, z, M.stone);
    grid.set(x, eaves + 9, z, M.wall);
}
