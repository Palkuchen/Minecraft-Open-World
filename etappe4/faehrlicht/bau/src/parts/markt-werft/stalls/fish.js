import { DECK, FEET } from "../site.js";

const PLACE = [-44, DECK, 33];
const [LEFT, RIGHT] = [-2, 4];
const BACK = -4;
/** Heights of the thin sailcloth from the front edge to the back, in half steps. */
const CLOTH = [[1, 3, "top"], [0, 4, "bottom"], [-1, 4, "top"], [-2, 5, "bottom"], [-3, 5, "top"], [-4, 6, "bottom"]];
const CATCH = ["stone_button", "warped_button", "polished_blackstone_button"];
/** Dorsal and belly row from nose to tail. */
const SIGN = [["facing=east", "facing=east,half=top"], null, null, null, ["facing=west", "facing=west,half=top"], ["facing=east,half=top", "facing=east"]];

/** Under a sail that slopes down to the customers. The trader stands in the gap between the tables. */
export function buildFishStall(canvas) {
    const frame = canvas.facing("west", PLACE);
    for (const x of [LEFT, RIGHT]) {
        frame.fill([x, 1, 0], [x, 3, 0], "stripped_dark_oak_log[axis=y]");
        frame.fill([x, 1, BACK], [x, 5, BACK], "stripped_dark_oak_log[axis=y]");
    }
    spreadSail(frame);
    layTables(frame);
    buildBack(frame);
    hangSign(frame.facing("south", [-2, 6, -3]));
    return [{ name: "Fischstand, Platz des Händlers", at: [PLACE[0], FEET, PLACE[2]] }, { name: "hinter dem Fischstand", at: frame.toWorld(1, 1, -2) }];
}

function spreadSail(frame) {
    for (let x = LEFT - 1; x <= RIGHT + 1; x++) {
        const cloth = (x - LEFT) % 2 === 0 ? "cyan_wool" : "white_wool";
        CLOTH.forEach(([z, y, type]) => frame.set(x, y, z, `${cloth}_slab[type=${type}]`));
    }
}

/** A pale table with one big fish and many small ones, a tub for what still swims. */
function layTables(frame) {
    frame.set(-1, 1, 0, "water_cauldron[level=3]");
    for (let x = 1; x < RIGHT; x++) {
        frame.set(x, 1, 0, "smooth_quartz");
        frame.set(x, 1, 1, "smooth_quartz_stairs[facing=north,half=top]");
        frame.set(x, 2, 1, `${CATCH[x % CATCH.length]}[face=floor,facing=${x % 2 ? "south" : "east"}]`);
    }
    frame.fill([1, 2, 0], [2, 2, 0], "dark_prismarine_slab");
    frame.set(RIGHT - 1, 2, 0, "warped_trapdoor[facing=west,half=bottom]");
    frame.set(RIGHT, 1, 1, "barrel[facing=up,open=true]");
    frame.set(LEFT, 1, 1, "barrel[facing=up,open=true]");
    frame.set(3, 1, -1, "barrel[facing=up]");
    frame.set(3, 1, -2, "mangrove_roots");
    frame.set(3, 2, -2, "mangrove_roots");
    frame.set(3, 1, -3, "composter[level=0]");
    frame.set(1, 3, -1, "lantern[hanging=true]");
    frame.set(1, 4, -1, "cyan_wool");
}

/** Boards below, drying racks above. From the rail one sees the dried fish. */
function buildBack(frame) {
    const middle = (LEFT + RIGHT) / 2;
    frame.fill([LEFT + 1, 1, BACK], [RIGHT - 1, 2, BACK], "spruce_planks");
    frame.fill([LEFT + 1, 5, BACK], [RIGHT - 1, 5, BACK], "stripped_dark_oak_log[axis=x]");
    frame.fill([middle, 1, BACK], [middle, 4, BACK], "stripped_dark_oak_log[axis=y]");
    for (const x of [-1, 0, 2, 3]) {
        frame.set(x, 3, BACK, "spruce_fence");
        frame.set(x, 4, BACK, "iron_chain[axis=y]");
        frame.set(x, 2, BACK - 1, `dead_${x % 2 ? "horn" : "tube"}_coral_wall_fan[facing=north,waterlogged=false]`);
    }
}

/** A fish on two poles tells from afar what is sold here. */
function hangSign(frame) {
    frame.set(2, 4, 0, "dark_prismarine_stairs[facing=east]");
    for (const x of [1, 3]) {
        frame.set(x, 0, 0, "dark_oak_fence");
        frame.set(x, 1, 0, "dark_oak_fence");
    }
    SIGN.forEach((shape, x) => {
        frame.set(x, 3, 0, shape ? `dark_prismarine_stairs[${shape[0]}]` : "dark_prismarine");
        frame.set(x, 2, 0, shape ? `smooth_quartz_stairs[${shape[1]}]` : "smooth_quartz");
    });
    frame.set(1, 3, 1, "polished_blackstone_button[face=wall,facing=south]");
    frame.set(1, 3, -1, "polished_blackstone_button[face=wall,facing=north]");
}
