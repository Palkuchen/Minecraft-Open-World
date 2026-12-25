const WARES = [
    "barrel[facing=south]", "barrel[facing=south]", "brown_wool", "barrel[facing=up]", "barrel[facing=south]", "white_wool", "hay_block[axis=x]",
    "barrel[facing=south]", "stripped_oak_log[axis=z]", "barrel[facing=south]", "cyan_wool", "composter[level=0]", "barrel[facing=south]", "honeycomb_block", "orange_wool",
];

/** Wares in a fixed order that never repeats side by side. */
export const wareAt = (column, row) => WARES[(column * 4 + row * 2 + 60) % WARES.length];

/** Shelves of posts and boards in front of a wall. The boards lie on every even layer. */
export function buildRack(frame, { from, to, posts, bottom, top, style, isFree = () => false }) {
    for (let x = from; x <= to; x++) {
        for (let y = bottom; y <= top; y++) {
            const isBoard = (y - bottom) % 2 === 1;
            if (posts.includes(x)) {
                frame.set(x, y, 0, `${style.frame}[axis=y]`);
            } else if (isBoard) {
                frame.set(x, y, 0, `${style.wood}_slab[type=top]`);
            } else if (!isFree(x, y)) {
                frame.set(x, y, 0, wareAt(x, y));
            }
        }
    }
}

/** Casks lie in a pyramid, three below, two in the middle, one on top. Seen from their round ends. */
export function caskPyramid(frame, width) {
    for (let row = 0; row < width; row++) {
        for (let x = 0; x < width - row; x++) {
            frame.set(x, row, 0, "barrel[facing=south]");
        }
    }
}
