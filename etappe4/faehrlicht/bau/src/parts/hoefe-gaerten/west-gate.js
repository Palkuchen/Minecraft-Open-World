import { LEVELS, WEST_GATE } from "../../../../entwurf/src/plan.js";
import { blockFor } from "../../base/palette.js";
import { pick } from "./ground.js";
import { buildGallery } from "./gate-gallery.js";
import { buildGreatLantern } from "./great-lantern.js";
import { buildGuardPorch, furnishGuardRoom } from "./guard-room.js";
import { hood, spire } from "./copper-hoods.js";

const GROUND = LEVELS[3].ground;
const BODY = { west: WEST_GATE.x - 4, east: WEST_GATE.x + 1 };
const PASSAGE = { north: WEST_GATE.z - 3, south: WEST_GATE.z + 4 };
const NORTH = { west: BODY.west, east: BODY.east, north: PASSAGE.north - 5, south: PASSAGE.north - 1 };
const SOUTH = { west: BODY.west, east: BODY.east, north: PASSAGE.south + 1, south: PASSAGE.south + 4 };
const TOP = { north: GROUND + 16, south: GROUND + 14 };
const ARCH = GROUND + 6;
const PLINTH = GROUND + 2;
const REACH = { west: WEST_GATE.x - 6, east: WEST_GATE.x + 6, north: WEST_GATE.z - 10, south: WEST_GATE.z + 10 };

export function buildWestGate(canvas) {
    canvas.fill([REACH.west, GROUND + 1, REACH.north], [REACH.east, GROUND + 4, REACH.south], "air");
    layRoad(canvas);
    raiseTower(canvas, NORTH, TOP.north, [GROUND + 12]);
    raiseTower(canvas, SOUTH, TOP.south, [GROUND + 9]);
    buildArch(canvas);
    hangLeaf(canvas);
    buildGallery(canvas, { ...BODY, ...PASSAGE, floor: ARCH + 2 });
    spire(canvas, NORTH, TOP.north + 1);
    hood(canvas, SOUTH, TOP.south + 1);
    furnishGuardRoom(canvas, NORTH, GROUND);
    buildGuardPorch(canvas, { x: BODY.east + 1, ground: GROUND, north: SOUTH.north, south: REACH.south - 1 });
    buildGreatLantern(canvas.facing("west", [BODY.west, GROUND + 5, NORTH.north + 2]));
    buildGreatLantern(canvas.facing("west", [BODY.west, GROUND + 5, SOUTH.south - 1]));
    buildGreatLantern(canvas.facing("east", [BODY.east, GROUND + 7, NORTH.north + 2]));
    buildWallStubs(canvas);
    const feet = GROUND + 1;
    return [
        { name: "west gate, passage", at: [WEST_GATE.x - 1, feet, WEST_GATE.z] },
        { name: "west gate, town side", at: [REACH.east, feet, WEST_GATE.z] },
        { name: "west gate, land side", at: [REACH.west, feet, WEST_GATE.z + 1] },
        { name: "west gate, passage at the north wall", at: [WEST_GATE.x - 1, feet, PASSAGE.north] },
        { name: "west gate, passage at the south wall", at: [WEST_GATE.x - 1, feet, PASSAGE.south] },
        { name: "west gate, guard room", at: [BODY.east - 1, feet, NORTH.north + 2] },
        { name: "west gate, guard post", at: [WEST_GATE.x + 3, feet, WEST_GATE.z + 8] },
    ];
}

const masonry = (x, y, z) => (y <= PLINTH ? blockFor("wallDark", x, y, z) : blockFor("wall", x, y, z));

function layRoad(canvas) {
    canvas.fill([REACH.west, GROUND, PASSAGE.north], [REACH.east, GROUND, PASSAGE.south], (x, y, z) => {
        const isKerb = z === PASSAGE.north || z === PASSAGE.south;
        const isTrack = z === PASSAGE.north + 2 || z === PASSAGE.south - 2;
        return isKerb ? "polished_tuff" : isTrack ? "mud_bricks" : pick(["stone_bricks", "andesite", "stone_bricks", "packed_mud"], x, z, 81);
    });
    canvas.fill([BODY.east + 1, GROUND, NORTH.north + 1], [BODY.east + 2, GROUND, NORTH.south], "polished_andesite");
    canvas.fill([REACH.west, GROUND + 1, PASSAGE.north], [REACH.east, ARCH, PASSAGE.south], "air");
}

/** Hollow, with quoins at the corners, slits with light behind them and a corbel table below the roof. */
function raiseTower(canvas, { west, east, north, south }, top, slits) {
    canvas.fill([west, GROUND, north], [east, GROUND, south], "polished_andesite");
    canvas.fill([west, GROUND + 1, north], [east, top, south], (x, y, z) => {
        const sideX = x === west || x === east;
        const sideZ = z === north || z === south;
        if (!sideX && !sideZ) {
            return "air";
        }
        const isQuoin = sideX && sideZ && y % 2 === 0;
        return isQuoin ? "polished_tuff" : masonry(x, y, z);
    });
    canvas.fill([west + 1, top, north + 1], [east - 1, top, south - 1], "spruce_planks");
    slits.forEach((y) => cutSlits(canvas, { west, east, north, south }, y));
    for (let x = west - 1; x <= east + 1; x++) {
        canvas.set(x, top, north - 1, "tuff_brick_stairs[facing=south,half=top]");
        canvas.set(x, top, south + 1, "tuff_brick_stairs[facing=north,half=top]");
    }
    for (let z = north; z <= south; z++) {
        canvas.set(west - 1, top, z, "tuff_brick_stairs[facing=east,half=top]");
        canvas.set(east + 1, top, z, "tuff_brick_stairs[facing=west,half=top]");
    }
}

function cutSlits(canvas, { west, east, north, south }, y) {
    const [middleX, middleZ] = [Math.floor((west + east) / 2), Math.floor((north + south) / 2)];
    for (const [x, z] of [[west, middleZ], [east, middleZ], [middleX, north], [middleX, south]]) {
        canvas.fill([x, y, z], [x, y + 1, z], "glass_pane");
        canvas.set(x, y + 2, z, "chiseled_tuff_bricks");
    }
    canvas.fill([west + 1, y - 1, north + 1], [east - 1, y - 1, south - 1], "spruce_planks");
    canvas.fill([middleX, y, middleZ], [middleX, y + 1, middleZ], "ochre_froglight");
}

/** The way through is eight wide and six high, higher in the middle, with a raised grille. */
function buildArch(canvas) {
    const { north, south } = PASSAGE;
    canvas.fill([BODY.west, ARCH + 1, north], [BODY.east, ARCH + 2, south], (x, y, z) => blockFor("wallDark", x, y, z));
    canvas.fill([BODY.west, ARCH + 1, north + 2], [BODY.east, ARCH + 1, south - 2], "air");
    for (let x = BODY.west; x <= BODY.east; x++) {
        const isRib = x === BODY.west || x === BODY.east;
        const stone = isRib ? "polished_tuff" : "tuff_brick";
        canvas.set(x, ARCH, north, `${stone}_stairs[facing=north,half=top]`);
        canvas.set(x, ARCH, south, `${stone}_stairs[facing=south,half=top]`);
        canvas.set(x, ARCH + 1, north + 1, `${stone}_stairs[facing=north,half=top]`);
        canvas.set(x, ARCH + 1, south - 1, `${stone}_stairs[facing=south,half=top]`);
    }
    canvas.fill([BODY.west + 1, ARCH + 1, north + 2], [BODY.west + 1, ARCH + 1, south - 2], "iron_bars");
    for (const x of [BODY.west + 3, BODY.east - 1]) {
        canvas.fill([x, ARCH + 2, north + 1], [x, ARCH + 2, south - 1], "stripped_dark_oak_log[axis=z]");
    }
    for (const z of [north + 3, south - 3]) {
        canvas.set(BODY.west + 3, ARCH + 1, z, "lantern[hanging=true]");
    }
}

/** The one leaf of the gate rests open in a niche of the south tower. */
function hangLeaf(canvas) {
    const z = SOUTH.north;
    const [from, to] = [BODY.west + 1, BODY.east - 1];
    canvas.fill([from, GROUND + 1, z], [to, ARCH - 1, z], (x, y) => {
        const isBand = y === GROUND + 2 || y === ARCH - 2;
        return isBand ? (x === from ? "waxed_cut_copper" : "stripped_spruce_log[axis=x]") : "stripped_dark_oak_log[axis=y]";
    });
    canvas.fill([from, GROUND + 1, z + 1], [to, ARCH, z + 1], (x, y, pz) => masonry(x, y, pz));
    canvas.fill([from, ARCH, z], [to, ARCH, z], "dark_oak_planks");
}

/** Short ends of the town wall lean on both towers and crumble into the meadow. */
function buildWallStubs(canvas) {
    const [west, east] = [BODY.west + 1, BODY.east - 1];
    for (const { z, height } of [{ z: NORTH.north - 1, height: 6 }, { z: NORTH.north - 2, height: 4 }, { z: SOUTH.south + 1, height: 5 }, { z: SOUTH.south + 2, height: 3 }]) {
        canvas.fill([west, GROUND + 1, z], [east, GROUND + height, z], (x, y, pz) => masonry(x, y, pz));
        canvas.set(west, GROUND + height + 1, z, "stone_brick_wall");
        canvas.set(east, GROUND + height + 1, z, "stone_brick_wall");
    }
}
