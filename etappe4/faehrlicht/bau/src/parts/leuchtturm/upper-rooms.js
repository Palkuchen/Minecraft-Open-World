import { chair } from "../../kit/furniture.js";
import { STOREYS } from "./shape.js";

const WOOD = "spruce";
/** Sea, islands and the coast, laid out in carpets. */
const CHART = [["blue", "light_blue", "green"], ["cyan", "blue", "yellow"]];

export function furnishMapRoom(room) {
    CHART.forEach((row, z) => row.forEach((color, x) => {
        room.set(x - 1, 1, z, "stripped_dark_oak_log[axis=x]");
        room.set(x - 1, 2, z, `${color}_carpet`);
    }));
    for (const [x, z] of [[-3, 2], [-2, 3], [3, 1]]) {
        room.fill([x, 1, z], [x, 3, z], "bookshelf");
    }
    room.set(2, 1, 3, "cartography_table");
    room.set(2, 2, 3, "candle[candles=3,lit=true]");
    room.set(-3, 1, -2, "lectern[facing=east]");
    room.set(-4, 1, -1, "barrel[facing=east]");
    room.set(-4, 2, -1, "potted_fern");
    room.set(-4, 1, 1, "barrel[facing=up]");
    room.set(-4, 2, 1, "candle[candles=2,lit=true]");
    [-1, 0, 1].forEach((x) => room.set(x, 1, 4, `${WOOD}_stairs[facing=south]`));
    chair(room.facing("south", [-2, 0, 0]), "dark_oak", "west");
    return { name: "map room", at: [0, -2] };
}

/** The clockwork that turns the lamp stands in the middle, tools and spare glass around it. */
export function furnishWorkshop(room, storey) {
    const top = STOREYS[storey].ceiling - STOREYS[storey].floor - 1;
    room.set(0, 1, 0, "waxed_copper_block");
    room.fill([0, 2, 0], [0, top, 0], "waxed_lightning_rod");
    room.set(0, 3, 0, "waxed_chiseled_copper");
    for (const [x, z, facing] of [[1, 0, "east"], [-1, 0, "west"], [0, 1, "south"], [0, -1, "north"]]) {
        room.set(x, 3, z, `waxed_copper_trapdoor[facing=${facing},half=bottom]`);
    }
    room.set(-1, 1, -4, "smithing_table");
    room.set(0, 1, -4, "crafting_table");
    room.set(1, 1, -4, "barrel[facing=south]");
    room.set(1, 2, -4, "candle[candles=3,lit=true]");
    room.set(-2, 1, -3, "anvil[facing=east]");
    room.set(2, 1, -3, "light_gray_stained_glass");
    room.set(2, 2, -3, "light_gray_stained_glass");
    room.set(3, 1, -2, "barrel[facing=up]");
    room.set(-3, 1, -2, "grindstone[face=floor,facing=east]");
    room.set(-4, 1, -1, "barrel[facing=east]");
    room.set(-4, 2, -1, "potted_fern");
    room.set(-4, 1, 1, "barrel[facing=up]");
    return { name: "workshop", at: [0, -2] };
}
