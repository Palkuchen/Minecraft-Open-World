import { layRowingBoat } from "./rowing-boat.js";
import { DECK, SEA, chance, pile } from "./timber.js";

const AXIS = -28;
const ROOM = { west: -70, east: -61, half: 3, floor: 58 };
const DOOR = -56;
const STAGE = { west: -53, east: -50, north: -31, south: -25 };
const CROWN = DECK - 1;
const BASIN = { west: -70, east: -64, north: -31, south: -28 };
const MASONRY = ["stone_bricks", "stone_bricks", "stone_bricks", "cracked_stone_bricks", "mossy_stone_bricks"];
const RIBS = [-70, -66, -62];
const GRAIN = 371;

const masonry = (x, y, z) => MASONRY[Math.floor(chance(x + y * 57, z, GRAIN) * MASONRY.length)];

/** A forgotten boat house under the quay. A stair at the quay leads down to a landing stage and its small door. */
export function buildCellar(canvas) {
    digRoom(canvas);
    fillBasin(canvas);
    digEntrance(canvas);
    buildStage(canvas);
    furnish(canvas);
    return [
        { name: "Anleger am Bootskeller", at: [-52, SEA + 1, AXIS] },
        { name: "Bootskeller", at: [-63, ROOM.floor + 1, AXIS] },
        { name: "Bootskeller, hinten", at: [-68, ROOM.floor + 1, AXIS + 2] },
    ];
}

/** Straight walls, turned stairs as the spring of the vault and ribs under its crown. */
function digRoom(canvas) {
    const { west, east, half, floor } = ROOM;
    canvas.fill([west - 1, floor - 1, AXIS - half - 1], [east + 1, CROWN - 1, AXIS + half + 1], masonry);
    canvas.fill([west, CROWN, AXIS - half], [east, CROWN, AXIS + half], masonry);
    canvas.fill([west, floor, AXIS - half], [east, floor, AXIS + half], (x, y, z) => (chance(x, z, GRAIN + 1) < 0.25 ? "andesite" : "polished_andesite"));
    canvas.fill([west, floor + 1, AXIS - half], [east, CROWN - 1, AXIS + half], "air");
    for (let x = west; x <= east; x++) {
        const isRib = RIBS.includes(x);
        const stone = isRib ? "polished_andesite" : "stone_brick";
        for (const [side, facing] of [[-1, "north"], [1, "south"]]) {
            canvas.set(x, CROWN - 1, AXIS + side * half, isRib ? "polished_andesite" : "stone_bricks");
            canvas.set(x, CROWN - 2, AXIS + side * half, `${stone}_stairs[facing=${facing},half=top]`);
            canvas.set(x, CROWN - 1, AXIS + side * (half - 1), `${stone}_stairs[facing=${facing},half=top]`);
        }
    }
}

function fillBasin(canvas) {
    const { west, east, north, south } = BASIN;
    const { floor } = ROOM;
    canvas.fill([west - 1, floor - 2, north - 1], [east + 1, floor - 1, south + 1], masonry);
    canvas.fill([west, floor - 1, north], [east, floor - 1, south], "water");
    canvas.fill([west, floor, north], [east, floor, south], "air");
    canvas.fill([west, floor, south + 1], [east, floor, south + 1], "stone_bricks");
    layRowingBoat(canvas.facing("south", [-67, 0, AXIS - 2]), floor - 1, { half: 2, wood: "dark_oak", trim: "spruce", benches: [0] });
    canvas.set(-64, floor, AXIS - 2, "iron_chain[axis=x]");
}

/** From the door the steps go down between two cheeks. */
function digEntrance(canvas) {
    const { floor } = ROOM;
    canvas.fill([-60, floor, AXIS - 2], [DOOR + 1, CROWN, AXIS + 2], masonry);
    canvas.fill([-58, SEA, AXIS], [DOOR + 1, CROWN, AXIS], "air");
    for (let step = 0; step < 3; step++) {
        const x = -58 - step;
        canvas.fill([x, SEA - step, AXIS - 1], [x, CROWN - 1, AXIS + 1], "air");
        canvas.fill([x, SEA - 1 - step, AXIS - 1], [x, SEA - 1 - step, AXIS + 1], "stone_brick_stairs[facing=east]");
    }
    canvas.set(-58, CROWN, AXIS, "air");
    canvas.set(-59, CROWN, AXIS, "air");
    canvas.set(DOOR, SEA, AXIS, "spruce_door[facing=west,half=lower]");
    canvas.set(DOOR, SEA + 1, AXIS, "spruce_door[facing=west,half=upper]");
    for (const side of [-1, 1]) {
        canvas.fill([DOOR + 1, SEA - 1, AXIS + side], [DOOR + 1, CROWN, AXIS + side], "polished_andesite");
    }
    canvas.fill([DOOR + 1, DECK, AXIS], [DOOR + 1, DECK, AXIS + 1], "stone_brick_slab");
}

/** The threshold lies below the water, so the stage around it forms a low rim. */
function buildStage(canvas) {
    const { west, east, north, south } = STAGE;
    canvas.fill([-54, SEA - 1, AXIS - 1], [-54, SEA, AXIS + 1], masonry);
    canvas.set(-54, SEA, AXIS, "air");
    canvas.fill([west, SEA - 1, AXIS], [west, SEA - 1, AXIS], "stone_bricks");
    for (let x = west; x <= east; x++) {
        for (let z = north; z <= south; z++) {
            const isRim = x === east || z === north;
            canvas.set(x, SEA, z, isRim ? `stripped_dark_oak_log[axis=${x === east ? "z" : "x"}]` : "spruce_planks");
        }
    }
    canvas.set(west, SEA, AXIS, "spruce_stairs[facing=east]");
    canvas.set(west, SEA - 1, AXIS, "stone_bricks");
    for (const z of [south - 1, south]) {
        canvas.set(DOOR, DECK, z, "spruce_planks");
        canvas.set(DOOR + 1, DECK, z, "spruce_stairs[facing=west]");
        canvas.set(DOOR + 1, DECK - 1, z, "spruce_planks");
        canvas.set(DOOR + 2, DECK - 1, z, "spruce_stairs[facing=west]");
        canvas.set(DOOR + 2, SEA, z, "spruce_planks");
    }
    pile(canvas, east, north, DECK);
    canvas.set(east, DECK + 1, north, "lantern");
    pile(canvas, east, south, DECK - 1);
    pile(canvas, west, north, SEA);
    canvas.set(west, SEA + 1, north, "barrel[facing=up]");
    canvas.set(west + 1, SEA + 1, north, "composter[level=0]");
}

function furnish(canvas) {
    const { floor } = ROOM;
    const [front, south] = [floor + 1, AXIS + ROOM.half];
    for (const x of [-62, -66, -69]) {
        canvas.set(x, CROWN - 1, AXIS, "lantern[hanging=true]");
    }
    for (const x of [-68, -67, -65, -64]) {
        canvas.set(x, front, south, "spruce_slab[type=top]");
    }
    canvas.set(-68, front + 1, south, "candle[candles=3,lit=true]");
    canvas.set(-67, front + 1, south, "potted_fern");
    canvas.set(-65, front + 1, south, "flower_pot");
    canvas.set(-64, front + 1, south, "lantern");
    canvas.set(-66, front, south, "barrel[facing=north]");
    canvas.set(-66, front + 1, south, "barrel[facing=north]");
    canvas.set(-69, front, south, "crafting_table");
    canvas.set(-70, front, south, "barrel[facing=up]");
    canvas.set(-63, front, south, "bookshelf");
    canvas.set(-70, front, AXIS + 1, "spruce_stairs[facing=west]");
    canvas.set(-70, front, AXIS + 2, "spruce_slab[type=top]");
    canvas.set(-62, front, AXIS - 3, "barrel[facing=up]");
    canvas.set(-61, front, AXIS - 3, "barrel[facing=south]");
    canvas.set(-61, front + 1, AXIS - 3, "barrel[facing=up]");
    canvas.set(-61, front, AXIS + 3, "stripped_oak_wood");
    canvas.set(-62, front, AXIS + 3, "composter[level=0]");
}
