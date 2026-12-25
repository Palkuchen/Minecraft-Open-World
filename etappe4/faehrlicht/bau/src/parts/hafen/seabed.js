import { LEVELS } from "../../../../entwurf/src/plan.js";
import { hills } from "../../../../entwurf/src/noise.js";
import { ownerAt } from "../../zones.js";
import { SEABED, chance, wet } from "./timber.js";

const REACH = LEVELS[0].inner - 1;
const EAST = 40;
const FLOOR = SEABED + 1;
const MEADOW = { scale: 12, from: 0.25, density: 0.5, tall: 0.2 };
const GRAIN = 391;
const ROCKS = [[-20, -14, 2], [-37, -6, 1.6], [-9, 20, 2.3], [20, 24, 2.6], [32, -14, 2], [2, -28, 1.8], [-34, 34, 1.7], [-3, 45, 2.2], [24, -46, 1.9], [36, 12, 2.4]];
const CORAL = ["dead_brain_coral", "dead_tube_coral", "dead_horn_coral_fan", "dead_bubble_coral_fan"];

/** Meadows of seagrass, a few rocks and what fell overboard over the years. */
export function growSeabed(canvas) {
    ROCKS.forEach((rock) => layRock(canvas, rock));
    sinkThings(canvas);
    for (let x = -REACH; x <= EAST; x++) {
        for (let z = -REACH; z <= REACH; z++) {
            const isMeadow = hills(x, z, MEADOW.scale, GRAIN) > MEADOW.from && chance(x, z, GRAIN) < MEADOW.density;
            if (Math.hypot(x, z) < REACH && isMeadow && isFree(canvas, x, z)) {
                growGrass(canvas, x, z);
            }
        }
    }
}

const isFree = (canvas, x, z) => ownerAt(x, FLOOR, z) === "hafen" && canvas.get(x, FLOOR, z).name === "water" && canvas.get(x, FLOOR + 1, z).name === "water";

function growGrass(canvas, x, z) {
    if (chance(x, z, GRAIN + 1) < MEADOW.tall) {
        canvas.set(x, FLOOR, z, "tall_seagrass[half=lower]");
        canvas.set(x, FLOOR + 1, z, "tall_seagrass[half=upper]");
    } else {
        canvas.set(x, FLOOR, z, "seagrass");
    }
}

function layRock(canvas, [x, z, radius]) {
    const reach = Math.ceil(radius);
    for (let dx = -reach; dx <= reach; dx++) {
        for (let dz = -reach; dz <= reach; dz++) {
            const height = Math.round((radius - Math.hypot(dx, dz * 1.2)) * 1.1 + chance(x + dx, z + dz, GRAIN + 2));
            for (let up = 0; up < height; up++) {
                canvas.set(x + dx, FLOOR + up, z + dz, chance(x + dx, z + dz + up * 31, GRAIN + 3) < 0.4 ? "mossy_cobblestone" : "andesite");
            }
            if (height > 0 && chance(x + dx, z + dz, GRAIN + 4) < 0.25) {
                canvas.set(x + dx, FLOOR + height, z + dz, wet(CORAL[Math.floor(chance(x + dx, z + dz, GRAIN + 5) * CORAL.length)]));
            }
        }
    }
}

function sinkThings(canvas) {
    canvas.set(-26, FLOOR, -9, "barrel[facing=east]");
    canvas.set(-25, FLOOR, -8, "mangrove_roots[waterlogged=true]");
    canvas.set(30, FLOOR, 2, "stripped_dark_oak_log[axis=x]");
    canvas.set(31, FLOOR, 2, "stripped_dark_oak_log[axis=x]");
    canvas.set(31, FLOOR, 4, "barrel[facing=up]");
    sinkBoat(canvas, -14, -22);
    dropAnchor(canvas, -20, 10);
}

/** A rowing boat that never came back. */
function sinkBoat(canvas, x, z) {
    for (let dx = -2; dx <= 2; dx++) {
        canvas.set(x + dx, FLOOR, z, "dark_oak_planks");
        if (Math.abs(dx) < 2) {
            canvas.set(x + dx, FLOOR, z - 1, wet("dark_oak_stairs[facing=south,half=top]"));
            if (dx !== 0) {
                canvas.set(x + dx, FLOOR, z + 1, wet("dark_oak_stairs[facing=north,half=top]"));
            }
        }
    }
    canvas.set(x - 2, FLOOR + 1, z, wet("spruce_stairs[facing=west]"));
}

/** The stock lies across the flukes, as on every real anchor. */
function dropAnchor(canvas, x, z) {
    canvas.fill([x, FLOOR, z - 2], [x, FLOOR, z + 2], "polished_blackstone");
    canvas.set(x, FLOOR + 1, z - 2, wet("polished_blackstone_stairs[facing=north]"));
    canvas.set(x, FLOOR + 1, z + 2, wet("polished_blackstone_stairs[facing=south]"));
    canvas.fill([x, FLOOR + 1, z], [x, FLOOR + 3, z], wet("polished_blackstone_wall"));
    canvas.fill([x - 1, FLOOR + 3, z], [x + 1, FLOOR + 3, z], wet("polished_blackstone_wall"));
    canvas.set(x, FLOOR + 4, z, wet("iron_chain[axis=y]"));
}
