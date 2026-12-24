const STAIR = "waxed_cut_copper_stairs";
const FULL = "waxed_cut_copper";
const SLAB = "waxed_cut_copper_slab";

const grow = ({ west, east, north, south }, by) => ({ west: west - by, east: east + by, north: north - by, south: south + by });

function ring({ west, east, north, south }, visit) {
    for (let x = west; x <= east; x++) {
        for (let z = north; z <= south; z++) {
            const facing = z === north ? "south" : z === south ? "north" : x === west ? "east" : x === east ? "west" : null;
            if (facing) {
                visit(x, z, facing);
            }
        }
    }
}

const layStairs = (canvas, box, y) => ring(box, (x, z, facing) => canvas.set(x, y, z, `${STAIR}[facing=${facing}]`));
const layFull = (canvas, { west, east, north, south }, y) => canvas.fill([west, y, north], [east, y, south], FULL);

/** Steep and pointed: every course of stairs stands on a full one of the same size. */
export function spire(canvas, tower, y) {
    layFull(canvas, tower, y);
    layStairs(canvas, grow(tower, 1), y);
    layFull(canvas, tower, y + 1);
    layStairs(canvas, tower, y + 2);
    const inner = grow(tower, -1);
    canvas.fill([inner.west, y + 2, inner.north], [inner.east, y + 3, inner.south], FULL);
    layStairs(canvas, inner, y + 4);
    const core = grow(tower, -2);
    canvas.fill([core.west, y + 4, core.north], [core.east, y + 5, core.south], FULL);
    canvas.set(core.west, y + 6, core.north, `${STAIR}[facing=east]`);
    canvas.set(core.east, y + 6, core.north, `${STAIR}[facing=west]`);
    canvas.set(core.east, y + 7, core.north, "waxed_lightning_rod[facing=up]");
}

/** Low and rounded like a bell, with a small open lantern on the ridge. */
export function hood(canvas, tower, y) {
    ring(grow(tower, 1), (x, z) => canvas.set(x, y, z, SLAB));
    layFull(canvas, tower, y);
    layStairs(canvas, tower, y + 1);
    const inner = grow(tower, -1);
    layFull(canvas, inner, y + 1);
    layStairs(canvas, inner, y + 2);
    const middle = { west: inner.west + 1, east: inner.east - 1 };
    canvas.fill([middle.west, y + 2, inner.north], [middle.east, y + 2, inner.south], FULL);
    canvas.fill([middle.west, y + 3, inner.north], [middle.east, y + 3, inner.south], SLAB);
}
