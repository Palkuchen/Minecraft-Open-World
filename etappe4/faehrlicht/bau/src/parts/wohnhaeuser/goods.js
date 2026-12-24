import { chance } from "../../../../entwurf/src/noise.js";

/** Contents of a lean-to. The wall stands at z = 0, the posts at z = 3, the open space lies between. */
export function layFirewood(h, wall, { from, to }) {
    for (let x = from; x <= to; x++) {
        const rows = chance(x, h.seed, 151) < 0.7 ? 2 : 1;
        for (let y = 1; y <= rows; y++) {
            wall.set(x, y, 1, `${chance(x, y, h.seed) < 0.4 ? "oak" : "spruce"}_log[axis=z]`);
        }
    }
    const block = to - 1;
    wall.set(block, 1, 2, "stripped_oak_log[axis=y]");
    wall.set(from + 1, 1, 2, "spruce_log[axis=x]");
    hangLamp(h, wall, Math.round((from + to) / 2));
}

export function layBarrels(h, wall, { from, to }) {
    wall.set(from, 1, 1, "barrel[facing=up]");
    wall.set(from, 2, 1, "potted_fern");
    wall.set(from + 1, 1, 1, "barrel[facing=south]");
    wall.set(from + 1, 2, 1, "barrel[facing=south]");
    wall.set(from + 2, 1, 1, "barrel[facing=up]");
    wall.set(from + 1, 1, 2, "composter[level=0]");
    wall.set(to, 1, 1, "hay_block[axis=x]");
    wall.set(to, 1, 2, "water_cauldron[level=3]");
    wall.set(to - 1, 1, 1, "barrel[facing=up]");
    wall.set(to - 1, 2, 1, "candle[candles=3]");
    hangLamp(h, wall, Math.round((from + to) / 2));
}

/** A boat on two trestles with its keel up. */
export function layBoatWork(h, wall, { from, to }) {
    for (let x = from + 1; x < to; x++) {
        const isBow = x === from + 1 || x === to - 1;
        const inward = x === to - 1 ? "west" : "east";
        wall.set(x, 1, 1, isBow ? `oak_stairs[facing=${inward}]` : "spruce_stairs[facing=south]");
        wall.set(x, 1, 2, isBow ? `oak_stairs[facing=${inward}]` : "spruce_stairs[facing=north]");
    }
    wall.set(from, 1, 1, "barrel[facing=up]");
    wall.set(from, 2, 1, "potted_dead_bush");
    wall.set(to, 1, 1, "barrel[facing=up]");
    hangLamp(h, wall, Math.round((from + to) / 2));
}

/** Coils of rope and a wheel to twist them. */
export function layRopes(h, wall, { from, to }) {
    for (const [x, z, height] of [[from, 1, 2], [from + 1, 1, 1], [from, 2, 1], [to, 1, 1]]) {
        for (let y = 1; y <= height; y++) {
            wall.set(x, y, z, "hay_block[axis=y]");
        }
        wall.set(x, height + 1, z, "brown_carpet");
    }
    const wheel = to - 2;
    wall.set(wheel, 1, 1, "stripped_spruce_log[axis=y]");
    wall.set(wheel, 2, 1, "grindstone[face=floor,facing=south]");
    wall.fill([from + 2, 2, 1], [wheel - 1, 2, 1], "iron_chain[axis=x]");
    wall.set(to, 1, 2, "barrel[facing=up]");
    hangLamp(h, wall, Math.round((from + to) / 2));
}

/** A bench against the wall with a table in front, open to the garden. */
export function setBench(h, wall, { from, to }) {
    const { wood } = h.style;
    for (let x = from + 1; x < to; x++) {
        wall.set(x, 1, 1, `${wood}_stairs[facing=north]`);
    }
    wall.set(from, 1, 1, "barrel[facing=up]");
    wall.set(from, 2, 1, "potted_flowering_azalea_bush");
    wall.set(to, 1, 1, "barrel[facing=up]");
    wall.set(to, 2, 1, "candle[candles=3,lit=true]");
    const middle = Math.round((from + to) / 2);
    wall.set(middle, 1, 2, `${wood}_fence`);
    wall.set(middle, 2, 2, `${wood}_pressure_plate`);
    hangLamp(h, wall, middle + 1);
}

export function setWorkbench(h, wall, { from, to }) {
    const row = ["barrel[facing=up]", "crafting_table", "smooth_stone_slab[type=top]", "stripped_oak_log[axis=x]", "smithing_table", "barrel[facing=south]"];
    const things = ["candle[candles=2]", null, "potted_fern", null, null, "lantern"];
    for (let x = from; x <= to; x++) {
        const index = (x - from) % row.length;
        wall.set(x, 1, 1, row[index]);
        if (things[index]) {
            wall.set(x, 2, 1, things[index]);
        }
    }
    wall.set(to, 1, 2, "stripped_spruce_log[axis=x]");
    hangLamp(h, wall, Math.round((from + to) / 2));
}

function hangLamp(h, wall, x) {
    wall.set(x, 3, 1, `${h.style.frame}[axis=z]`);
    wall.set(x, 2, 1, "lantern[hanging=true]");
}
