const WALL_HEIGHT = 3;
const BAY = 3;
const PLASTER = ["calcite", "calcite", "white_terracotta"];

/** A timber room above the passage with windows to both sides and a gable roof between the towers. */
export function buildGallery(canvas, { west, east, north, south, floor }) {
    for (const [x, out] of [[west, "west"], [east, "east"]]) {
        for (let z = north; z <= south; z++) {
            canvas.fill([x, floor + 1, z], [x, floor + WALL_HEIGHT, z], isPost(z, north, south) ? "stripped_spruce_log[axis=y]" : (px, y) => PLASTER[(y + z) & 1]);
        }
        canvas.fill([x, floor, north], [x, floor, south], "stripped_dark_oak_log[axis=z]");
        lightWindows(canvas, { x, out, north, south, floor });
    }
    canvas.fill([west + 1, floor + 1, north], [east - 1, floor + WALL_HEIGHT, south], "air");
    for (const z of [north + 1, south - 1]) {
        canvas.fill([west + 2, floor + 1, z], [east - 2, floor + 2, z], "ochre_froglight");
    }
    layRoof(canvas, { west, east, north, south, y: floor + WALL_HEIGHT });
}

/** Posts at both ends and a pair in the middle leave two wide bays. */
const isPost = (z, north, south) => [z - north, south - z].some((distance) => distance === 0 || distance === BAY);

function lightWindows(canvas, { x, out, north, south, floor }) {
    const step = out === "west" ? -1 : 1;
    for (let z = north + 1; z < south; z++) {
        if (!isPost(z, north, south)) {
            canvas.set(x, floor + 2, z, "glass_pane");
            canvas.set(x + step, floor + 1, z, `dark_oak_trapdoor[facing=${out},half=top]`);
        }
    }
}

function layRoof(canvas, { west, east, north, south, y }) {
    const half = (east - west + 1) / 2;
    for (let z = north; z <= south; z++) {
        for (let step = 0; step <= half; step++) {
            canvas.set(west - 1 + step, y + step, z, "dark_oak_stairs[facing=east]");
            canvas.set(east + 1 - step, y + step, z, "dark_oak_stairs[facing=west]");
            if (step > 0) {
                canvas.fill([west - 1 + step, y + step - 1, z], [east + 1 - step, y + step - 1, z], step === 1 ? (px, py, pz) => canvas.get(px, py, pz).text : "dark_oak_planks");
            }
        }
        canvas.fill([west + half - 1, y + half + 1, z], [west + half, y + half + 1, z], "spruce_slab");
    }
}
