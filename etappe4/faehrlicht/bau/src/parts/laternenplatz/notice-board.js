import { GROUND } from "./site.js";

const HALF = 3;
const EAVES = GROUND + 6;
/** Blank sheets, a dot is bare board. */
const SHEETS = ["bp.bb", "bb.pb", ".pbb."];
const SHEET_WOOD = { b: "birch", p: "pale_oak" };

/** A roofed board that looks east. Sheets hang on the front, the back holds a shelf. */
export function buildNoticeBoard(canvas, { x, z }) {
    const frame = canvas.facing("east", [x, GROUND, z]);
    for (const side of [-HALF, HALF]) {
        frame.set(side, 1, 0, "polished_tuff");
        frame.fill([side, 2, 0], [side, 5, 0], "stripped_dark_oak_log[axis=y]");
    }
    frame.fill([1 - HALF, 1, 0], [HALF - 1, 1, 0], "spruce_slab[type=top]");
    frame.fill([1 - HALF, 2, 0], [HALF - 1, 4, 0], "spruce_planks");
    frame.fill([1 - HALF, 5, 0], [HALF - 1, 5, 0], "stripped_dark_oak_log[axis=x]");
    SHEETS.forEach((row, line) => [...row].forEach((sheet, index) => {
        if (sheet !== ".") {
            frame.set(index + 1 - HALF, 4 - line, 1, `${SHEET_WOOD[sheet]}_trapdoor[facing=south,half=bottom,open=true]`);
        }
    }));
    fitBack(frame);
    coverBoard(frame);
}

function fitBack(frame) {
    for (let x = 1 - HALF; x < HALF; x++) {
        frame.set(x, 2, -1, "spruce_trapdoor[facing=north,half=top]");
    }
    frame.set(-1, 3, -1, "potted_fern");
    frame.set(1, 3, -1, "candle[candles=3]");
}

function coverBoard(frame) {
    const top = EAVES - GROUND;
    for (let x = -HALF - 1; x <= HALF + 1; x++) {
        const wood = Math.abs(x) === HALF + 1 ? "spruce" : "dark_oak";
        frame.set(x, top, 1, `${wood}_stairs[facing=north]`);
        frame.set(x, top, -1, `${wood}_stairs[facing=south]`);
        frame.set(x, top, 0, `${wood}_planks`);
        frame.set(x, top + 1, 0, "spruce_slab");
    }
    for (const x of [-HALF, HALF]) {
        frame.set(x, 5, 1, "dark_oak_stairs[facing=north,half=top]");
        frame.set(x, 5, -1, "dark_oak_stairs[facing=south,half=top]");
    }
    frame.set(0, top, 1, "dark_oak_planks");
    frame.set(0, top - 1, 1, "lantern[hanging=true]");
}
