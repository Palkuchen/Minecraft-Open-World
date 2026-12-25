import { fullBlock } from "./styles.js";

/** A steep roof of stairs whose ridge runs along the local x axis, with a frame along both gables. */
export function buildGableRoof(frame, { z: middle, y: eaves, halfLength, halfWidth, style, ends = 1, wallAt }) {
    const length = halfLength + ends;
    const width = halfWidth + 1;
    for (let across = -width; across <= width; across++) {
        const layer = width - Math.abs(across);
        const y = eaves + layer;
        const uphill = across > 0 ? "north" : "south";
        for (let x = -length; x <= length; x++) {
            const material = Math.abs(x) === length ? style.wood : style.tiles;
            if (across === 0) {
                frame.set(x, y, middle, fullBlock(material));
                frame.set(x, y + 1, middle, `${style.wood}_slab`);
                continue;
            }
            frame.set(x, y, middle + across, `${material}_stairs[facing=${uphill}]`);
            if (layer > 0) {
                frame.set(x, y - 1, middle + across, Math.abs(x) >= length ? `${style.wood}_stairs[facing=${uphill === "north" ? "south" : "north"},half=top]` : fullBlock(style.wood));
            }
        }
        for (const x of [-halfLength, halfLength]) {
            for (let up = 0; up < layer - 1 && Math.abs(across) <= halfWidth; up++) {
                frame.set(x, eaves + up, middle + across, wallAt(across, up));
            }
        }
    }
}
