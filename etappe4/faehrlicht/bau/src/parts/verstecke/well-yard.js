import { plantYard } from "./yard-greenery.js";
import { buildYardWalls } from "./yard-walls.js";
import { buildSingingWell } from "./singing-well.js";

const GROUND = 70;
const WELL = { x: -78, z: 78 };
const PAVED = 4.6;
const WELL_EDGE = 2.5;
/** The way from the crates between haus-2 and haus-4 to the well. */
const PATH = [[-72, 74], [-73, 74], [-73, 75], [-72, 75], [-74, 75], [-74, 76], [-73, 76], [-75, 76], [-74, 77], [-73, 81], [-74, 81], [-74, 82], [-73, 82], [-74, 83], [-73, 84], [-74, 84], [-73, 85], [-74, 85]];
const WAY_OVER_CRATES = { x: -71, z: 73 };

/** A yard nobody sees from the street: walls, a tree and a well whose drops ring like bells. */
export function buildWellYard(canvas) {
    pave(canvas);
    openCrates(canvas);
    buildYardWalls(canvas);
    buildSingingWell(canvas, [WELL.x, GROUND, WELL.z]);
    furnish(canvas);
    plantYard(canvas);
    return [
        { name: "well yard, way over the crates", at: [WAY_OVER_CRATES.x, GROUND + 2, WAY_OVER_CRATES.z] },
        { name: "well yard, beside the singing well", at: [-74, GROUND + 1, 77] },
        { name: "well yard, bench under the tree", at: [-83, GROUND + 1, 77] },
        { name: "well yard, potting corner", at: [-73, GROUND + 1, 86] },
    ];
}

function pave(canvas) {
    const lay = (x, z, state) => {
        if (/^(grass_block|dirt)$/.test(canvas.get(x, GROUND, z).name) && canvas.isAir(x, GROUND + 1, z)) {
            canvas.set(x, GROUND, z, state);
        }
    };
    for (let x = WELL.x - 5; x <= WELL.x + 5; x++) {
        for (let z = WELL.z - 5; z <= WELL.z + 5; z++) {
            const far = Math.hypot(x - WELL.x, z - WELL.z);
            if (far < PAVED && far > WELL_EDGE) {
                lay(x, z, far < 3.7 ? "tuff_bricks" : (x + z) % 3 === 0 ? "moss_block" : "mossy_cobblestone");
            }
        }
    }
    PATH.forEach(([x, z]) => lay(x, z, (x * 2 + z) % 5 === 0 ? "mossy_stone_bricks" : "mossy_cobblestone"));
}

/** What looks like a heap of crates is a stile: a step up, a lid, a step down. */
function openCrates(canvas) {
    const { x, z } = WAY_OVER_CRATES;
    canvas.set(x + 1, GROUND + 1, z, "spruce_stairs[facing=west]");
    canvas.set(x, GROUND + 2, z, "spruce_trapdoor[facing=west,half=bottom]");
    canvas.set(x, GROUND + 1, z + 1, "spruce_stairs[facing=east]");
}

function furnish(canvas) {
    const y = GROUND + 1;
    for (const z of [76, 77, 78]) {
        canvas.set(-85, y, z, "dark_oak_stairs[facing=west]");
    }
    canvas.set(-85, y, 75, "barrel[facing=up]");
    canvas.set(-85, y + 1, 75, "lantern");
    canvas.set(-84, y, 75, "tuff_brick_wall");
    canvas.set(-84, y + 1, 75, "potted_blue_orchid");
    canvas.set(-72, y, 88, "barrel[facing=up]");
    canvas.set(-72, y + 1, 88, "lantern");
    canvas.set(-72, y, 87, "spruce_stairs[facing=east,half=top]");
    canvas.set(-72, y + 1, 87, "potted_allium");
    canvas.set(-72, y, 86, "spruce_stairs[facing=east,half=top]");
    canvas.set(-72, y + 1, 86, "potted_white_tulip");
    canvas.set(-72, y, 85, "water_cauldron[level=3]");
    canvas.set(-74, y, 88, "oak_stairs[facing=south]");
    canvas.set(-73, y, 88, "oak_stairs[facing=south]");
}
