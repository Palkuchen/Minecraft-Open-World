/** The figurehead: a gull with swept wings that carries a lantern below its breast. */
export function carveGull(canvas, [x, y, z]) {
    canvas.set(x, y + 1, z, "calcite");
    canvas.set(x, y, z, "smooth_quartz_stairs[facing=west,half=top]");
    canvas.set(x + 1, y + 1, z, "calcite");
    canvas.set(x + 1, y + 2, z, "smooth_quartz");
    canvas.set(x, y + 2, z, "smooth_quartz_stairs[facing=east]");
    canvas.set(x + 2, y + 2, z, "waxed_lightning_rod[facing=east]");
    for (const side of [-1, 1]) {
        canvas.set(x, y + 1, z + side, "smooth_quartz_slab[type=top]");
        canvas.set(x - 1, y + 2, z + side * 2, "smooth_quartz_slab");
        canvas.set(x, y + 2, z + side, "smooth_quartz_slab");
        canvas.set(x - 1, y + 1, z + side * 2, "smooth_quartz_slab[type=top]");
        canvas.set(x - 2, y + 2, z + side * 3, "andesite_slab");
        canvas.set(x + 1, y + 2, z + side, "polished_blackstone_button[face=wall,facing=" + (side > 0 ? "south" : "north") + "]");
    }
    canvas.set(x + 1, y, z, "lantern[hanging=true]");
}
