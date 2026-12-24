/** Places many single blocks: `[x, y, z, state]`. */
export function put(frame, cells) {
    cells.forEach((cell) => frame.set(...cell));
}

/** A table top without legs in the way, for benches on both sides. */
export function longTable(frame, [x0, y, z0], [x1, z1], wood) {
    frame.fill([x0, y, z0], [x1, y, z1], `${wood}_slab[type=top]`);
}

/** Outdoors: closed towards the street, with room for knees at the side of the bench. */
export function terraceTable(frame, [x0, y, z], x1, wood) {
    frame.fill([x0, y, z], [x1, y, z], `${wood}_stairs[facing=south,half=top]`);
}

/** Guests on this row sit with their back to `back`. */
export function bench(frame, [x0, y, z0], [x1, z1], wood, back) {
    frame.fill([x0, y, z0], [x1, y, z1], `${wood}_stairs[facing=${back}]`);
}

export function smallTable(frame, [x, y, z], wood) {
    frame.set(x, y, z, `${wood}_fence`);
    frame.set(x, y + 1, z, `${wood}_pressure_plate`);
}

/** Lies on its side, split for the winter, two rows deep in `width` columns. */
export function woodpile(frame, [x, y, z], width, height, axis = "z") {
    for (let column = 0; column < width; column++) {
        const rows = height - (column % 3 === 2 ? 1 : 0);
        for (let row = 0; row < rows; row++) {
            frame.set(x + column, y + row, z, `${(column + row) % 3 === 1 ? "oak" : "spruce"}_log[axis=${axis}]`);
        }
    }
}

export function hangLantern(frame, [x, ceiling, z], drop = 0) {
    for (let link = 1; link <= drop; link++) {
        frame.set(x, ceiling - link, z, "iron_chain[axis=y]");
    }
    frame.set(x, ceiling - drop - 1, z, "lantern[hanging=true]");
}
