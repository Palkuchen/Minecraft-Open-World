import { bed, chair, table } from "../../kit/furniture.js";
import { STOREYS, cellsWhere, isRoom, within } from "./shape.js";
import { furnishMapRoom, furnishWorkshop } from "./upper-rooms.js";

const WOOD = "spruce";
const ROSE_RADIUS = 3.7;
const RUG_RADIUS = 2.3;

export function furnishRooms(frame) {
    const furnish = [furnishEntrance, furnishOilStore, furnishHome, furnishMapRoom, furnishWorkshop];
    return furnish.map((fill, storey) => {
        const room = frame.facing("south", [0, STOREYS[storey].floor, 0]);
        const { name, at: [x, z] } = fill(room, storey);
        hangLamps(room, storey);
        return { name, at: [x, STOREYS[storey].floor + 1, z] };
    });
}

/** Two beams under the ceiling carry the lamps. They stop where the stair passes. */
function hangLamps(room, storey) {
    const top = STOREYS[storey].ceiling - STOREYS[storey].floor - 1;
    for (const z of [-2, 1]) {
        for (const [x] of cellsWhere((x, across) => across === z && isRoom(storey)(x, across))) {
            room.setIfAir(x, top, z, "stripped_dark_oak_log[axis=x]");
        }
    }
    for (const [x, z] of [[-2, -2], [1, -2], [-1, 1]]) {
        room.set(x, top - 1, z, "iron_chain");
        room.set(x, top - 2, z, "lantern[hanging=true]");
    }
}

/** Four long points, four short ones and a ring around them. */
function roseBlock(x, z) {
    if (Math.hypot(x, z) > ROSE_RADIUS - 1) {
        return x === 0 || z === 0 ? "orange_terracotta" : "polished_andesite";
    }
    if (x === 0 && z === 0) {
        return "waxed_oxidized_cut_copper";
    }
    return x === 0 || z === 0 ? "orange_terracotta" : Math.abs(x) === Math.abs(z) ? "calcite" : "polished_tuff";
}

/** A compass rose in the floor, a bench for guests and the desk with the visitors' book. */
function furnishEntrance(room) {
    cellsWhere(within(ROSE_RADIUS)).forEach(([x, z]) => room.set(x, 0, z, roseBlock(x, z)));
    [-1, 0, 1].forEach((x) => room.set(x, 1, -5, `${WOOD}_stairs[facing=north]`));
    room.fill([-4, 1, -3], [-4, 3, -3], "bookshelf");
    room.fill([-3, 1, -4], [-3, 3, -4], "bookshelf");
    room.set(-2, 1, -4, "barrel[facing=south]");
    room.set(-2, 2, -4, "potted_fern");
    room.set(-4, 1, -2, "barrel[facing=east]");
    room.set(-4, 2, -2, "potted_azure_bluet");
    [-1, 0, 1].forEach((z) => room.set(-5, 1, z, "dark_oak_slab[type=top]"));
    room.set(-5, 2, -1, "candle[candles=3,lit=true]");
    room.set(-5, 2, 1, "potted_cornflower");
    chair(room.facing("south", [-4, 0, 0]), WOOD, "east");
    for (const [x, z] of [[4, -3], [3, -4]]) {
        room.set(x, 1, z, "barrel[facing=up]");
    }
    room.set(4, 2, -3, "barrel[facing=west]");
    room.set(3, 2, -4, "potted_flowering_azalea_bush");
    room.set(4, 1, -2, "composter[level=0]");
    room.set(-4, 1, 3, "barrel[facing=up]");
    room.set(-4, 2, 3, "potted_fern");
    return { name: "entrance", at: [0, 0] };
}

/** Two copper tanks with pipes, barrels and crates below the stair. */
function furnishOilStore(room) {
    for (const [west, tap] of [[-3, -2], [2, 2]]) {
        room.fill([west, 1, -4], [west + 1, 1, -3], "waxed_cut_copper");
        room.fill([west, 2, -4], [west + 1, 3, -3], "waxed_copper_block");
        room.fill([west, 4, -4], [west + 1, 4, -3], "waxed_cut_copper_slab");
        room.set(tap, 2, -2, "lever[face=wall,facing=south]");
        room.set(tap, 1, -2, "cauldron");
    }
    room.fill([-1, 3, -4], [1, 3, -4], "waxed_lightning_rod[facing=east]");
    for (const [x, y, z, facing] of [[-4, 1, 3, "east"], [-4, 2, 3, "up"], [-3, 1, 4, "up"], [-4, 1, 2, "east"], [-4, 2, 2, "east"], [5, 1, -1, "west"], [5, 1, 1, "up"], [4, 1, 2, "west"], [4, 2, 2, "up"], [4, 1, 3, "up"], [4, 1, -2, "up"], [-1, 1, -5, "south"]]) {
        room.set(x, y, z, `barrel[facing=${facing}]`);
    }
    room.set(5, 2, 1, "candle[candles=2,lit=true]");
    room.set(1, 1, -5, "stripped_oak_log[axis=z]");
    room.set(1, 1, -4, "stripped_oak_log[axis=z]");
    room.set(4, 1, 1, "stripped_oak_log[axis=x]");
    return { name: "oil store", at: [0, 0] };
}

/** The keeper sleeps in the south, cooks in the northeast and eats at the window to the town. */
function furnishHome(room) {
    for (const [x, z] of cellsWhere(within(RUG_RADIUS))) {
        room.set(x, 0, z, Math.hypot(x, z) > 1.5 ? "white_wool" : "light_blue_wool");
    }
    bed(room.facing("north", [1, 0, 5]), WOOD, "light_blue");
    room.set(2, 1, 4, "barrel[facing=north]");
    room.set(2, 2, 4, "candle[candles=3,lit=true]");
    room.set(-1, 1, 5, "barrel[facing=north]");
    room.set(-1, 2, 5, "potted_allium");
    room.fill([4, 1, 3], [4, 3, 3], "bookshelf");
    room.fill([3, 1, 4], [3, 3, 4], "bookshelf");
    room.set(4, 1, 2, "barrel[facing=west]");
    room.set(4, 2, 2, "potted_fern");
    table(room.facing("south", [5, 0, 0]), WOOD);
    chair(room.facing("south", [5, 0, 1]), WOOD, "south");
    chair(room.facing("south", [5, 0, -1]), WOOD, "north");
    buildStove(room);
    return { name: "keeper's room", at: [0, 0] };
}

function buildStove(room) {
    room.fill([4, 1, -3], [4, 3, -3], "bricks");
    room.fill([3, 1, -4], [3, 3, -4], "bricks");
    room.set(3, 0, -3, "bricks");
    room.set(3, 1, -3, "campfire[lit=true,facing=south]");
    room.set(3, 3, -3, "bricks");
    room.fill([3, 4, -3], [3, 6, -3], "brick_wall");
    room.set(4, 1, -2, "water_cauldron[level=3]");
    room.set(2, 1, -4, "smooth_stone");
    room.set(2, 2, -4, "cake");
    room.set(1, 1, -4, "barrel[facing=south]");
    room.set(1, 2, -4, "potted_oxeye_daisy");
}
