import { DECK } from "../site.js";

const PLACE = [-52, DECK, 20];
const HALF = 2;
const BACK = -4;
const MIDDLE = BACK / 2;
const EAVES = 5;
const KINDS = ["lantern", "waxed_copper_lantern", "lantern", "waxed_exposed_copper_lantern"];

/** The stall is itself a huge lantern with a cap and a handle, big enough to work in. */
export function buildLanternStall(canvas) {
    const frame = canvas.facing("south", PLACE);
    for (const x of [-HALF, HALF]) {
        for (const z of [0, BACK]) {
            frame.fill([x, 1, z], [x, EAVES - 1, z], "dark_oak_log[axis=y]");
        }
    }
    setPanes(frame.facing("east", [HALF, 0, MIDDLE]));
    setPanes(frame.facing("west", [-HALF, 0, MIDDLE]));
    setPanes(frame.facing("north", [0, 0, BACK]));
    frame.fill([1 - HALF, EAVES - 1, 0], [HALF - 1, EAVES - 1, 0], "stripped_dark_oak_log[axis=x]");
    layCap(frame);
    hangLanterns(frame);
    furnish(frame);
    return [{ name: "im Laternenstand", at: frame.toWorld(0, 1, -2) }];
}

function setPanes(side) {
    side.fill([-1, 1, 0], [1, 1, 0], "dark_oak_planks");
    side.fill([-1, 2, 0], [1, 3, 0], "orange_stained_glass_pane");
    side.fill([0, 2, 0], [0, 3, 0], "yellow_stained_glass_pane");
    side.fill([-1, 4, 0], [1, 4, 0], "stripped_dark_oak_log[axis=x]");
    side.fill([-1, 1, 1], [1, 1, 1], "dark_oak_trapdoor[facing=south,half=top]");
}

function layCap(frame) {
    for (let step = 0; step < 3; step++) {
        const wide = HALF + 1 - step;
        const y = EAVES + step;
        frame.fill([-wide, y, MIDDLE - wide], [wide, y, MIDDLE + wide], (x, _, z) => {
            const [across, along] = [x, z - MIDDLE];
            if (Math.max(Math.abs(across), Math.abs(along)) < wide) {
                return "dark_oak_planks";
            }
            const facing = Math.abs(along) === wide ? (along > 0 ? "north" : "south") : across > 0 ? "west" : "east";
            return `dark_oak_stairs[facing=${facing}]`;
        });
    }
    const top = EAVES + 2;
    frame.set(0, top, MIDDLE, "dark_oak_planks");
    frame.set(0, top + 1, MIDDLE, "stripped_dark_oak_wood");
    for (const [x, facing] of [[-1, "east"], [1, "west"]]) {
        frame.set(x, top + 1, MIDDLE, `dark_oak_stairs[facing=${facing},half=top]`);
        frame.set(x, top + 2, MIDDLE, "stripped_dark_oak_wood");
        frame.set(x, top + 3, MIDDLE, `dark_oak_stairs[facing=${facing}]`);
    }
    frame.set(0, top + 3, MIDDLE, "stripped_dark_oak_wood");
}

function hangLanterns(frame) {
    const under = EAVES - 1;
    [-3, -1, 1, 3].forEach((x, index) => frame.set(x, under, 1, `${KINDS[index]}[hanging=true]`));
    for (const side of [-HALF - 1, HALF + 1]) {
        frame.set(side, under, -2, "waxed_copper_lantern[hanging=true]");
        frame.set(side, under, BACK - 1, "lantern[hanging=true]");
    }
    frame.set(0, under, BACK - 1, "waxed_copper_lantern[hanging=true]");
    frame.set(1, under, MIDDLE, "lantern[hanging=true]");
}

function furnish(frame) {
    for (const x of [-1, 1]) {
        frame.set(x, 1, 0, "dark_oak_planks");
        frame.set(x, 1, 1, "dark_oak_trapdoor[facing=south,half=bottom,open=true]");
    }
    frame.set(-1, 2, 0, "waxed_copper_lantern");
    frame.set(1, 2, 0, "candle[candles=4,lit=true]");
    frame.set(-HALF, 1, 1, "barrel[facing=up]");
    frame.set(-HALF, 2, 1, "lantern");
    frame.set(1, 1, BACK + 1, "smithing_table");
    frame.set(-1, 1, BACK + 1, "barrel[facing=up]");
    frame.set(-1, 2, BACK + 1, "white_candle[candles=3]");
}
