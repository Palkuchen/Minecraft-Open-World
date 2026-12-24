const HALF = { x: 3, z: 2 };
const TOP = 4;

/** An open house of beams with leaves on top. Two benches face each other over a table. */
export function buildArbor(canvas, [x, ground, z]) {
    const { x: wide, z: deep } = HALF;
    canvas.fill([x - wide, ground, z - deep], [x + wide, ground, z + deep], (px, _, pz) => ((px - x) % 2 === 0 ? "spruce_planks" : (pz - z) % 2 === 0 ? "stripped_spruce_log[axis=x]" : "spruce_planks"));
    for (const side of [-1, 1]) {
        for (const post of [-wide, wide]) {
            canvas.set(x + post, ground + 1, z + side * deep, "polished_tuff");
            canvas.fill([x + post, ground + 2, z + side * deep], [x + post, ground + TOP - 1, z + side * deep], "stripped_oak_log[axis=y]");
            canvas.set(x + post - Math.sign(post), ground + TOP - 1, z + side * deep, `spruce_stairs[facing=${post > 0 ? "east" : "west"},half=top]`);
        }
        canvas.fill([x - wide - 1, ground + TOP, z + side * deep], [x + wide + 1, ground + TOP, z + side * deep], "stripped_oak_log[axis=x]");
    }
    layRoof(canvas, x, ground + TOP, z);
    furnish(canvas, x, ground, z);
}

/** Cross beams, and leaves that lie on them more densely at the back. */
function layRoof(canvas, x, y, z) {
    for (let dx = -HALF.x; dx <= HALF.x; dx++) {
        for (let dz = -HALF.z - 1; dz <= HALF.z + 1; dz++) {
            if (dx % 2 !== 0) {
                canvas.set(x + dx, y + 1, z + dz, "spruce_slab");
            } else if (Math.abs(dz) < HALF.z || dx === 0) {
                canvas.set(x + dx, y + 1, z + dz, (dx + dz) % 3 === 0 ? "flowering_azalea_leaves" : "azalea_leaves");
            }
        }
    }
    canvas.fill([x - HALF.x, y + 2, z + 1], [x - HALF.x + 2, y + 2, z + 2], "azalea_leaves");
    canvas.set(x - HALF.x, y, z + 1, "flowering_azalea_leaves");
    canvas.fill([x, y, z - 1], [x, y, z + 1], "stripped_oak_log[axis=z]");
    canvas.set(x, y - 1, z, "lantern[hanging=true]");
}

function furnish(canvas, x, ground, z) {
    const back = x - HALF.x;
    canvas.fill([back, ground + 1, z - 1], [back, ground + 1, z + 1], "spruce_stairs[facing=west]");
    canvas.fill([back, ground + 2, z - 1], [back, ground + 2, z + 1], "spruce_fence");
    canvas.fill([back + 1, ground + 1, z + 2], [back + 4, ground + 1, z + 2], "spruce_stairs[facing=south]");
    canvas.fill([back + 2, ground + 1, z], [back + 3, ground + 1, z], "spruce_slab[type=top]");
    canvas.set(back + 2, ground + 2, z, "potted_oxeye_daisy");
    canvas.set(back + 3, ground + 2, z, "candle[candles=2,lit=true]");
}
