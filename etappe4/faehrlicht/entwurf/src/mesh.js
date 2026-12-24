import { M, MATERIALS } from "./materials.js";

const IS_THIN = MATERIALS.map(({ size }) => size < 1);

const FACES = [
    { axis: 0, sign: 1, u: 2, v: 1 },
    { axis: 0, sign: -1, u: 2, v: 1 },
    { axis: 1, sign: 1, u: 0, v: 2 },
    { axis: 1, sign: -1, u: 0, v: 2 },
    { axis: 2, sign: 1, u: 0, v: 1 },
    { axis: 2, sign: -1, u: 0, v: 1 },
];

/** Joins equal neighbouring faces to large rectangles. Calls `emit` with corners, normal and material. */
export function eachQuad(grid, emit) {
    const size = [grid.width, grid.height, grid.depth];
    const stride = [1, grid.width * grid.depth, grid.width];
    for (const { axis, sign, u, v } of FACES) {
        const mask = new Uint8Array(size[u] * size[v]);
        for (let slice = 0; slice < size[axis]; slice++) {
            fillMask(grid.cells, mask, { size, stride, axis, sign, u, v, slice });
            joinMask(mask, size[u], size[v], (fromU, fromV, width, height, material) => {
                const origin = [0, 0, 0];
                origin[axis] = slice + (sign > 0 ? 1 : 0);
                origin[u] = fromU;
                origin[v] = fromV;
                emit({ origin, u, v, width, height, axis, sign, material });
            });
        }
    }
}

function fillMask(cells, mask, { size, stride, axis, sign, u, v, slice }) {
    const outside = sign > 0 ? slice === size[axis] - 1 : slice === 0;
    const hiddenRim = outside && !(axis === 1 && sign > 0);
    for (let b = 0; b < size[v]; b++) {
        const row = slice * stride[axis] + b * stride[v];
        for (let a = 0; a < size[u]; a++) {
            const index = row + a * stride[u];
            const material = cells[index];
            const neighbour = outside ? M.air : cells[index + sign * stride[axis]];
            const seen = neighbour === M.air || IS_THIN[neighbour] || (neighbour === M.water && material !== M.water);
            mask[b * size[u] + a] = material !== M.air && !IS_THIN[material] && seen && !hiddenRim ? material : 0;
        }
    }
}

function joinMask(mask, width, height, emit) {
    for (let b = 0; b < height; b++) {
        for (let a = 0; a < width; ) {
            const material = mask[b * width + a];
            if (!material) {
                a++;
                continue;
            }
            let wide = 1;
            while (a + wide < width && mask[b * width + a + wide] === material) {
                wide++;
            }
            let tall = 1;
            while (b + tall < height && rowMatches(mask, (b + tall) * width + a, wide, material)) {
                tall++;
            }
            for (let row = 0; row < tall; row++) {
                mask.fill(0, (b + row) * width + a, (b + row) * width + a + wide);
            }
            emit(a, b, wide, tall, material);
            a += wide;
        }
    }
}

function rowMatches(mask, start, length, material) {
    for (let offset = 0; offset < length; offset++) {
        if (mask[start + offset] !== material) {
            return false;
        }
    }
    return true;
}

/** Posts, lamps and flowers are smaller than a block. A post reaches the block above and below. */
export function eachThinBlock(grid, emit) {
    const { west, bottom, north } = grid.bounds;
    grid.cells.forEach((material, index) => {
        if (IS_THIN[material]) {
            const layer = grid.width * grid.depth;
            const x = (index % grid.width) + west;
            const z = (Math.floor(index / grid.width) % grid.depth) + north;
            emit({ x, y: Math.floor(index / layer) + bottom, z, material });
        }
    });
}
