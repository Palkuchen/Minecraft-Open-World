import { Catwalk } from "./catwalk.js";

const WOOD = "oak";
const RAIL = "spruce";
const POST = "stripped_spruce_log[axis=y]";
const LAMP = "lantern";
const GROUND = 71;

/** The hidden stair behind haus-5, climbing east. */
const STAIR = { west: -68, steps: 7, z: [-90, -89] };
const LANDING = { x: [-61, -59], y: GROUND + STAIR.steps - 1 };
/** Steps over the northern planks of haus-5 up to its keel. */
const HULL_STEPS = { x: [-60, -59], z: -88, y: 78 };
const KEEL = { x: [-67, -59], y: 81, z: -82 };
const LEDGE = { x: [-72, -69], z: [-83, -81] };
/** Rope bridge to haus-3 and the steps over its northern tiles. */
const BRIDGE = { x: [-71, -70], y: 81, z: [-80, -76] };
const ROOF_STEPS = 3;
const RIDGE = { x: [-76, -70], y: 85, z: -72 };
const TERRACE = { x: [-76, -72], y: 84, z: [-71, -68] };
/** From the ridge to the mast in the yard behind haus-3. */
const GANGWAY = { x: [-76, -75], y: 85, z: [-80, -73] };

const board = `${WOOD}_planks`;
const slab = `${WOOD}_slab`;
const step = (facing) => `${WOOD}_stairs[facing=${facing}]`;
const between = (value, [from, to]) => value >= from && value <= to;

export function buildRoofPath(canvas) {
    const way = new Catwalk(canvas);
    climbFromYard(canvas, way);
    crossHull(canvas, way);
    crossBridge(canvas, way);
    walkRidge(canvas, way);
    way.rail(RAIL, {
        open: (x, z, feet) => (feet < GROUND + 2 && x < STAIR.west) || (between(x, GANGWAY.x) && z < GANGWAY.z[0]),
        rope: (x, z) => between(z, BRIDGE.z) || (z < KEEL.z && x < LANDING.x[0]),
    });
    hangLamps(canvas);
    hideStair(canvas);
    furnishTerrace(canvas);
    return [
        { name: "roof path, foot of the hidden stair", at: [STAIR.west - 1, GROUND, STAIR.z[1]] },
        { name: "roof path, keel of haus-5", at: [-64, KEEL.y + 1, KEEL.z] },
        { name: "roof path, terrace on haus-3", at: [-74, TERRACE.y + 1, -70] },
    ];
}

function climbFromYard(canvas, way) {
    for (let up = 0; up < STAIR.steps; up++) {
        way.layAll([STAIR.west + up, STAIR.west + up], GROUND + up, STAIR.z, step("east"));
    }
    way.layAll(LANDING.x, LANDING.y, STAIR.z, board);
    for (const x of [-62, LANDING.x[1]]) {
        canvas.fill([x, GROUND, STAIR.z[0]], [x, LANDING.y - 1, STAIR.z[0]], POST);
    }
    canvas.fill([LANDING.x[1], GROUND, STAIR.z[1]], [LANDING.x[1], LANDING.y - 1, STAIR.z[1]], POST);
}

/** Up over the round planks and along the keel to the west stem. */
function crossHull(canvas, way) {
    const { x, z, y } = HULL_STEPS;
    canvas.fill([x[0], y - 1, z], [x[1], y - 1, z], board);
    way.layAll(x, y, [z, z], step("south"));
    canvas.fill([x[0], y, z + 1], [x[1], y, z + 1], board);
    way.layAll(x, y + 1, [z + 1, z + 1], step("south"));
    way.layAll(x, y + 2, [z + 2, z + 2], step("south"));
    way.layAll(x, y + 2, [z + 3, z + 3], board);
    way.layAll(x, y + 3, [z + 4, z + 4], step("south"));
    way.layAll(KEEL.x, KEEL.y, [KEEL.z - 1, KEEL.z - 1], board);
    way.layAll(KEEL.x, KEEL.y, [KEEL.z, KEEL.z], null);
}

function crossBridge(canvas, way) {
    way.lay(-68, KEEL.y, KEEL.z - 1, board);
    way.lay(-68, KEEL.y + 1, KEEL.z, null, { half: true });
    way.layAll(LEDGE.x, KEEL.y, LEDGE.z, board);
    for (const [x, z] of [[-72, -83], [-72, -81], [-69, -83]]) {
        canvas.set(x, GROUND, z, "stone_bricks");
        canvas.fill([x, GROUND + 1, z], [x, KEEL.y - 1, z], POST);
    }
    canvas.fill([-71, KEEL.y - 1, -83], [-70, KEEL.y - 1, -83], "stripped_spruce_log[axis=x]");
    canvas.set(-72, KEEL.y - 1, -82, "stripped_spruce_log[axis=z]");
    canvas.set(-71, KEEL.y - 2, -83, `${RAIL}_stairs[facing=west,half=top]`);
    canvas.set(-70, KEEL.y - 2, -83, `${RAIL}_stairs[facing=east,half=top]`);
    for (let z = BRIDGE.z[0]; z <= BRIDGE.z[1]; z++) {
        way.layAll(BRIDGE.x, BRIDGE.y, [z, z], `${WOOD}_slab[type=top]`);
    }
    for (let up = 0; up < ROOF_STEPS; up++) {
        const z = BRIDGE.z[1] + 1 + up;
        way.layAll(BRIDGE.x, BRIDGE.y + 1 + up, [z, z], step("south"));
    }
}

function walkRidge(canvas, way) {
    for (let x = RIDGE.x[0]; x <= RIDGE.x[1]; x++) {
        way.lay(x, RIDGE.y, RIDGE.z, null, { half: true });
    }
    canvas.fill([-76, RIDGE.y - 1, -73], [-72, RIDGE.y - 1, -73], board);
    way.layAll([-74, -72], RIDGE.y, [-73, -73], slab);
    way.layAll(TERRACE.x, TERRACE.y, TERRACE.z, board);
    way.layAll(GANGWAY.x, GANGWAY.y, GANGWAY.z, slab);
    for (const x of GANGWAY.x) {
        canvas.fill([x, GANGWAY.y - 1, -80], [x, GANGWAY.y - 1, -74], "stripped_spruce_log[axis=z]");
        canvas.fill([x, 81, -76], [x, GANGWAY.y - 2, -76], `${RAIL}_fence`);
        canvas.set(x, GANGWAY.y - 2, -74, `${RAIL}_fence`);
    }
}

/** Lanterns stand on rail posts, close enough for the whole way. */
function hangLamps(canvas) {
    const posts = [[-65, -91], [-58, -90], [-61, -86], [-61, -84], [-67, -81], [-58, -82], [-73, -83], [-72, -79], [-69, -76], [-69, -72], [-77, -75], [-74, -78], [-71, -67], [-77, -67]];
    for (const [x, z] of posts) {
        const y = [88, 87, 86, 85, 84, 83, 82, 81, 80, 79, 78, 77, 76, 75].find((height) => canvas.get(x, height, z).name.endsWith("_fence"));
        if (y) {
            canvas.setIfAir(x, y + 1, z, LAMP);
        }
    }
}

/** Firewood under the steps, crates in front and a den below the landing. */
function hideStair(canvas) {
    for (let up = 1; up < 5; up++) {
        const x = STAIR.west + up;
        canvas.fill([x, GROUND, STAIR.z[0]], [x, GROUND + up - 1, STAIR.z[1]], up % 2 === 0 ? "oak_log[axis=z]" : "spruce_log[axis=z]");
    }
    canvas.set(-69, GROUND, -88, "barrel[facing=up]");
    canvas.set(-69, GROUND, -87, "barrel[facing=west]");
    canvas.set(-69, GROUND + 1, -88, "barrel[facing=west]");
    canvas.set(-69, GROUND + 1, -87, "potted_fern");
    canvas.set(-70, GROUND, -88, "composter[level=0]");
    canvas.set(-70, GROUND + 1, -91, "azalea_leaves");
    canvas.set(-69, GROUND + 1, -91, "oak_leaves");
    canvas.set(-60, LANDING.y - 1, -90, "lantern[hanging=true]");
    canvas.set(-61, GROUND, -90, "oak_stairs[facing=north]");
    canvas.set(-60, GROUND, -90, "barrel[facing=south]");
    canvas.set(-60, GROUND + 1, -90, "potted_cornflower");
}

/** A place to rest with a view of the harbour. */
function furnishTerrace(canvas) {
    const y = TERRACE.y + 1;
    canvas.set(-76, y, -69, "spruce_stairs[facing=west]");
    canvas.set(-76, y, -70, "spruce_stairs[facing=west]");
    canvas.fill([-77, y + 1, -70], [-77, y + 1, -69], `${RAIL}_fence`);
    canvas.set(-74, y, -68, "oak_fence");
    canvas.set(-74, y + 1, -68, "oak_pressure_plate");
    canvas.set(-72, y, -68, "composter[level=0]");
    canvas.set(-72, y + 1, -68, "azalea_leaves");
    canvas.set(-72, y, -69, "light_blue_wool_slab");
    canvas.set(-73, y, -68, "yellow_wool_slab");
}
