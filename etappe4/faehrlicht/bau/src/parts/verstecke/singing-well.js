const EDGE = 2;
const COPPER = "waxed_oxidized_cut_copper";
const TRIM = "waxed_weathered_cut_copper";
const POST_HEIGHT = 3;

/** A round basin under a small copper roof. Bowls, rods and crystals hang above the water. */
export function buildSingingWell(canvas, [cx, ground, cz]) {
    const at = (dx, dy, dz, state) => canvas.set(cx + dx, ground + dy, cz + dz, state);
    fillBasin(at);
    raiseRoof(at);
    hangChimes(at);
    at(-EDGE, 2, 0, "candle[candles=3,lit=true]");
    at(EDGE, 2, 1, "potted_lily_of_the_valley");
    at(1, 2, -EDGE, "waxed_weathered_copper_trapdoor[facing=north,half=bottom]");
}

function fillBasin(at) {
    for (let dx = -EDGE; dx <= EDGE; dx++) {
        for (let dz = -EDGE; dz <= EDGE; dz++) {
            const far = Math.max(Math.abs(dx), Math.abs(dz));
            const isCorner = Math.abs(dx) === EDGE && Math.abs(dz) === EDGE;
            if (isCorner) {
                continue;
            }
            const isMiddle = dx === 0 || dz === 0;
            at(dx, 0, dz, dx === 0 && dz === 0 ? "sea_lantern" : far < EDGE ? "dark_prismarine" : "tuff_bricks");
            at(dx, 1, dz, far < EDGE ? "water" : isMiddle ? "chiseled_tuff_bricks" : "polished_tuff");
        }
    }
}

const slope = (dx, dz) => (Math.abs(dx) >= Math.abs(dz) ? (dx > 0 ? "west" : "east") : dz > 0 ? "north" : "south");

function raiseRoof(at) {
    for (const [dx, dz] of [[-EDGE, -EDGE], [EDGE, -EDGE], [-EDGE, EDGE], [EDGE, EDGE]]) {
        for (let dy = 1; dy <= POST_HEIGHT; dy++) {
            at(dx, dy, dz, "tuff_brick_wall");
        }
    }
    for (const [reach, metal] of [[2, TRIM], [1, COPPER]]) {
        for (let dx = -reach; dx <= reach; dx++) {
            for (let dz = -reach; dz <= reach; dz++) {
                if (Math.max(Math.abs(dx), Math.abs(dz)) === reach) {
                    at(dx, POST_HEIGHT + 3 - reach, dz, `${metal}_stairs[facing=${slope(dx, dz)}]`);
                }
            }
        }
    }
    at(0, POST_HEIGHT + 3, 0, COPPER);
    at(0, POST_HEIGHT + 4, 0, "waxed_oxidized_lightning_rod[facing=up]");
}

/** The deeper a piece hangs, the lower it sounds. Crystals point down like drops. */
function hangChimes(at) {
    const chain = "waxed_weathered_copper_chain[axis=y]";
    const bowl = "waxed_exposed_copper_trapdoor[facing=north,half=top]";
    at(0, POST_HEIGHT + 2, 0, chain);
    at(0, POST_HEIGHT + 1, 0, chain);
    at(0, POST_HEIGHT, 0, "soul_lantern[hanging=true]");
    for (const [dx, dz, length] of [[-1, -1, 2], [1, 1, 2], [1, -1, 1], [-1, 1, 1]]) {
        for (let link = 0; link < length; link++) {
            at(dx, POST_HEIGHT + 1 - link, dz, chain);
        }
        at(dx, POST_HEIGHT + 1 - length, dz, bowl);
    }
    for (const dz of [-1, 1]) {
        at(0, POST_HEIGHT + 1, dz, "amethyst_cluster[facing=down]");
    }
    for (const dx of [-1, 1]) {
        at(dx, POST_HEIGHT + 1, 0, "waxed_lightning_rod[facing=down]");
        at(dx, POST_HEIGHT, 0, dx > 0 ? "waxed_lightning_rod[facing=down]" : "air");
    }
}
