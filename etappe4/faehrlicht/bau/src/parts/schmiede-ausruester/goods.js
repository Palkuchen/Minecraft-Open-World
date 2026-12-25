/** One backpack of wool with a buckle in front and a rolled blanket on top. Its front looks south. */
export function backpack(frame, color, blanket = "white") {
    frame.set(0, 0, 0, `${color}_wool`);
    frame.set(0, 0, 1, "dark_oak_button[face=wall,facing=south]");
    frame.set(0, 1, 0, `${blanket}_wool_slab`);
}

/** The rings of the cut wood read as wound rope. `axis` points at the viewer. */
export function ropeCoil(frame, axis = "z") {
    frame.set(0, 0, 0, `stripped_oak_log[axis=${axis}]`);
}
