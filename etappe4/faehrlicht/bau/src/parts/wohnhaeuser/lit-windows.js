import { chance } from "../../../../entwurf/src/noise.js";
import { fullBlock } from "../../kit/styles.js";
import { FLOOR_HEIGHT, pick } from "../../kit/walls.js";

const ATTIC = 5;
const PLANES = [1, 0, -1];
const BEHIND = ["bookshelf", "stripped_oak_wood", "yellow_terracotta", "oak_planks", "bookshelf"];
const PLANTS = ["potted_fern", "potted_oxeye_daisy", "potted_cornflower", "potted_azalea_bush", "potted_allium"];
const CURTAINS = ["white", "yellow", "light_blue", "white", "orange", "cyan"];
/** A corner cell with windows on two sides: a drawn curtain with light behind it. */
const LIT_CURTAIN = "ochre_froglight";

/** A home nobody can enter: solid inside, with a small lit scene behind every pane. */
export function fillClosedHome(h) {
    const { frame, half, back, eaves, floors, style } = h;
    const filling = fullBlock(style.wood);
    frame.fill([1 - half, 1, back + 1], [half - 1, eaves - 1, -2], filling);
    if (floors > 1) {
        frame.fill([1 - half, FLOOR_HEIGHT + 1, -1], [half - 1, eaves - 1, -1], filling);
    }
    const windows = Object.values(h.sides).flatMap(({ wall, reach }) => findWindows(wall, reach, eaves));
    const claims = new Map();
    for (const { wall, x, y, z } of windows) {
        const key = String(wall.toWorld(x, y, z - 1));
        claims.set(key, (claims.get(key) ?? 0) + 1);
        for (let dx = -1; dx <= 1; dx++) {
            const above = dx === 0 ? 1 : 0;
            for (let dy = -1; dy <= above; dy++) {
                wall.setIfAir(x + dx, y + dy, z - 1, filling);
                wall.setIfAir(x + dx, y + dy, z - 2, filling);
            }
        }
    }
    windows.filter(({ row }) => row === 0).forEach(({ wall, x, y, z }) => claims.has(String(wall.toWorld(x, y - 1, z - 1))) || wall.set(x, y - 1, z - 1, filling));
    const isScene = (wall, place) => claims.has(String(wall.toWorld(...place)));
    for (const { wall, x, y, z, height, row } of windows) {
        if (!isScene(wall, [x, y, z - 2])) {
            wall.set(x, y, z - 2, pick(BEHIND, x + row, 0, h.seed + z));
        }
        const shared = claims.get(String(wall.toWorld(x, y, z - 1))) > 1;
        wall.set(x, y, z - 1, shared ? LIT_CURTAIN : sceneAt(h, { x, z, height, row }));
    }
    return [];
}

/** All panes of one side with their place in the window: `row` counts from below. */
function findWindows(wall, reach, eaves) {
    const isPane = (x, y, z) => wall.get(x, y, z).name === "glass_pane";
    const found = [];
    for (let x = -reach + 1; x < reach; x++) {
        for (const z of PLANES) {
            for (let y = 1; y < eaves + ATTIC; y++) {
                if (isPane(x, y, z) && !(z < 1 && isPane(x, y, z + 1))) {
                    let [low, high] = [y, y];
                    while (isPane(x, low - 1, z)) {
                        low--;
                    }
                    while (isPane(x, high + 1, z)) {
                        high++;
                    }
                    found.push({ wall, x, y, z, row: y - low, height: high - low + 1 });
                }
            }
        }
    }
    return found;
}

/** Either a hanging lamp over a plant, or a half drawn curtain with a lamp on the sill. */
function sceneAt({ seed }, { x, z, height, row }) {
    const top = row === height - 1;
    if (height === 1) {
        return "lantern[hanging=true]";
    }
    if (chance(seed, x + z * 7, 141) < 0.5) {
        return top ? "lantern[hanging=true]" : pick(PLANTS, x, row, seed);
    }
    return top ? `${CURTAINS[Math.abs(seed) % CURTAINS.length]}_wool_slab[type=top]` : "lantern";
}
