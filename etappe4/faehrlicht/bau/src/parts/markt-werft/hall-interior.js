import { shelf } from "../../kit/furniture.js";

const DINGHY = { half: 2, up: 1 };
const TIES = [-3, 0, 3];

export function furnishHall(frame, { half, back, style, eaves }) {
    hangLamps(frame, { back, style, eaves });
    buildBench(frame.facing("south", [0, 0, back + 1]), style);
    buildDinghy(frame.facing("south", [0, 0, back / 2]), style);
    storeOars(frame.facing("west", [half - 1, 0, back / 2]));
    storeRopes(frame.facing("east", [1 - half, 0, back / 2]), style);
    return [
        { name: "Werfthalle, Tor", at: frame.toWorld(0, 1, -1) },
        { name: "Werfthalle, Werkbank", at: frame.toWorld(-2, 1, back + 2) },
        { name: "Werfthalle, Ruderlager", at: frame.toWorld(half - 2, 1, back / 2) },
    ];
}

/** Tie beams carry the lamps and hold the walls together. */
function hangLamps(frame, { back, style, eaves }) {
    for (const x of TIES) {
        frame.fill([x, eaves - 1, back + 1], [x, eaves - 1, -1], `${style.frame}[axis=z]`);
        for (const z of [-1, back + 1]) {
            frame.set(x, eaves - 2, z, `${style.wood}_stairs[facing=${z === -1 ? "south" : "north"},half=top]`);
        }
        frame.fill([x, eaves, back / 2], [x, eaves + 4, back / 2], `${style.frame}[axis=y]`);
    }
    for (const x of [-3, 3]) {
        frame.set(x, eaves - 2, back / 2, "iron_chain[axis=y]");
        frame.set(x, eaves - 3, back / 2, "lantern[hanging=true]");
    }
    for (const z of [-2, back + 2]) {
        frame.set(0, eaves - 2, z, "lantern[hanging=true]");
    }
}

/** Along the back wall: benches with tools, above them a shelf with the model of a boat. */
function buildBench(wall, { wood }) {
    wall.set(-4, 1, 0, "crafting_table");
    wall.set(-3, 1, 0, `${wood}_slab[type=top]`);
    wall.set(-2, 1, 0, `${wood}_slab[type=top]`);
    wall.set(-1, 1, 0, "smithing_table");
    wall.set(-3, 2, 0, "grindstone[face=floor,facing=south]");
    wall.set(-2, 2, 0, "candle[candles=3,lit=true]");
    wall.set(1, 1, 0, "fletching_table");
    wall.set(2, 1, 0, `${wood}_slab[type=top]`);
    wall.set(3, 1, 0, `${wood}_slab[type=top]`);
    wall.set(4, 1, 0, "stonecutter[facing=south]");
    wall.set(3, 2, 0, "potted_fern");
    wall.fill([-1, 3, 0], [1, 3, 0], `${wood}_slab[type=top]`);
    wall.set(-1, 4, 0, "acacia_stairs[facing=east,half=top]");
    wall.set(0, 4, 0, "acacia_planks");
    wall.set(1, 4, 0, "acacia_stairs[facing=west,half=top]");
    wall.set(0, 5, 0, "white_wool_slab");
}

/** A small boat on the rails of the floor, nearly done. */
function buildDinghy(frame, { wood }) {
    const { half, up } = DINGHY;
    for (let x = -half; x <= half; x++) {
        if (Math.abs(x) === half) {
            frame.set(x, up, 0, `acacia_stairs[facing=${x < 0 ? "east" : "west"},half=top]`);
            frame.set(x, up + 1, 0, `spruce_stairs[facing=${x < 0 ? "west" : "east"}]`);
            continue;
        }
        frame.set(x, up, 0, "acacia_planks");
        for (const [side, inward] of [[-1, "south"], [1, "north"]]) {
            frame.set(x, up, side, `acacia_stairs[facing=${inward},half=top]`);
            frame.set(x, up + 1, side, `spruce_trapdoor[facing=${inward},open=true]`);
        }
    }
    frame.set(0, up + 1, 0, `${wood}_slab`);
}

/** Oars stand in a rack with their blades up. */
function storeOars(wall) {
    for (const x of [-3, -2, -1, 0]) {
        wall.fill([x, 1, 0], [x, 3, 0], x % 2 === 0 ? "spruce_fence" : "oak_fence");
        wall.set(x, 4, 0, `${x % 2 === 0 ? "spruce" : "oak"}_trapdoor[facing=south,open=true]`);
    }
    wall.set(2, 1, 0, "barrel[facing=up]");
    wall.set(3, 1, 0, "barrel[facing=south]");
    wall.set(3, 2, 0, "barrel[facing=up]");
    wall.set(2, 2, 0, "candle[candles=2,lit=true]");
}

/** Coils of rope, sailcloth and a loom. */
function storeRopes(wall, { wood }) {
    wall.set(-3, 1, 0, "loom[facing=south]");
    wall.set(-2, 1, 0, "white_wool");
    wall.set(-2, 2, 0, "white_wool_slab");
    wall.set(-1, 1, 0, "orange_wool_slab");
    wall.set(1, 1, 0, "hay_block[axis=y]");
    wall.set(2, 1, 0, "hay_block[axis=y]");
    wall.set(1, 2, 0, "hay_block[axis=y]");
    wall.set(3, 1, 0, "composter[level=0]");
    shelf(wall.facing("south", [-3, 1, 0]), wood, 3, 3, ["flower_pot", "candle[candles=2]", "potted_cactus"]);
}
