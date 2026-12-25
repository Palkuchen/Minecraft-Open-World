import { chance } from "../../../../entwurf/src/noise.js";

const YARD = { x: [-90, -72], z: [75, 91] };
const IVY_TOP = 76;
const SEED = 47;
const IVY = ["oak_leaves", "azalea_leaves", "oak_leaves", "flowering_azalea_leaves"];
const SOIL = /^(grass_block|moss_block)$/;
const HERBS = ["fern", "firefly_bush", "fern", "short_grass", "lily_of_the_valley", "allium", "azalea"];
const SIDES = [[1, 0], [-1, 0], [0, 1], [0, -1]];
const MASONRY = /stone|andesite|tuff|cobble|brick/;
const TREE = { x: -84, y: 72, z: 80, height: 4 };

export function plantYard(canvas) {
    growTree(canvas);
    hideEntrance(canvas);
    for (let x = YARD.x[0]; x <= YARD.x[1]; x++) {
        for (let z = YARD.z[0]; z <= YARD.z[1]; z++) {
            hangIvy(canvas, x, z);
            sow(canvas, x, z);
        }
    }
}

const leaf = (x, y, z) => IVY[Math.floor(chance(x + y * 13, z, SEED) * IVY.length)];

/** Leaves hang down the town wall in strands of different length. */
function hangIvy(canvas, x, z) {
    const atWall = SIDES.some(([dx, dz]) => MASONRY.test(canvas.get(x + dx, IVY_TOP, z + dz).name));
    if (!atWall || chance(x, z, SEED + 1) > 0.6) {
        return;
    }
    const length = 1 + Math.floor(chance(x, z, SEED + 2) * 5);
    for (let y = IVY_TOP; y > IVY_TOP - length && canvas.isAir(x, y, z); y--) {
        canvas.set(x, y, z, leaf(x, y, z));
    }
}

/** Herbs on the ledges and between the stones, denser where nobody walks. */
function sow(canvas, x, z) {
    for (const [y, share] of [[71, 0.22], [72, 0.6], [73, 0.6]]) {
        if (canvas.isAir(x, y, z) && SOIL.test(canvas.get(x, y - 1, z).name) && chance(x, z, SEED + y) < share) {
            canvas.set(x, y, z, HERBS[Math.floor(chance(x, z, SEED + 9) * HERBS.length)]);
        }
    }
}

/** A crooked old tree on the ledge leans over bench and well. */
function growTree(canvas) {
    const { x, y, z, height } = TREE;
    canvas.fill([x, y, z], [x, y + height - 1, z], "dark_oak_log[axis=y]");
    canvas.fill([x + 1, y + height - 1, z - 1], [x + 1, y + height, z - 1], "dark_oak_log[axis=y]");
    canvas.set(x + 1, y + height - 1, z, "dark_oak_log[axis=x]");
    const crown = [x + 1, y + height + 1, z - 1];
    for (let dx = -3; dx <= 3; dx++) {
        for (let dy = -1; dy <= 2; dy++) {
            for (let dz = -3; dz <= 3; dz++) {
                const far = Math.hypot(dx, dy * 1.5, dz) + chance(x + dx + dy * 9, z + dz, SEED + 5) * 0.8;
                if (far < 3.3) {
                    canvas.setIfAir(crown[0] + dx, crown[1] + dy, crown[2] + dz, dy > 0 ? "flowering_azalea_leaves" : "azalea_leaves");
                }
            }
        }
    }
    canvas.set(x, y + height - 1, z + 1, "dark_oak_fence");
    canvas.set(x, y + height - 2, z + 1, "lantern[hanging=true]");
}

/** Leaves grow over the crates, only a low hole stays open. */
function hideEntrance(canvas) {
    for (const [x, from, to, z] of [[-70, 72, 75, 74], [-71, 72, 73, 75], [-72, 73, 75, 73], [-71, 74, 75, 74], [-71, 74, 76, 73], [-70, 74, 75, 73], [-72, 75, 75, 74]]) {
        for (let y = from; y <= to; y++) {
            canvas.setIfAir(x, y, z, leaf(x, y, z));
        }
    }
}
