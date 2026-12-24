const NEIGHBOURS = [-1, 0, 1].flatMap((dx) => [-1, 0, 1].flatMap((dy) => [-1, 0, 1].map((dz) => [dx, dy, dz]))).filter(([dx, dy, dz]) => Math.abs(dx) + Math.abs(dy) + Math.abs(dz) === 1);
const IGNORED = new Set(["air", "water", "light", "lily_pad"]);

/** Pieces that touch the ground nowhere, not even through other blocks. */
export function checkFloating(world) {
    const seen = new Uint8Array(world.cells.length);
    const solid = (index) => index >= 0 && !IGNORED.has(world.states[world.cells[index]].name);
    const spread = (start) => {
        const queue = [start];
        seen[start] = 1;
        for (let next = 0; next < queue.length; next++) {
            const [x, y, z] = world.place(queue[next]);
            for (const [dx, dy, dz] of NEIGHBOURS) {
                const index = world.index(x + dx, y + dy, z + dz);
                if (solid(index) && !seen[index]) {
                    seen[index] = 1;
                    queue.push(index);
                }
            }
        }
        return queue;
    };
    spread(0);
    const pieces = [];
    world.cells.forEach((_, index) => {
        if (solid(index) && !seen[index]) {
            const piece = spread(index);
            pieces.push([world.place(index), `${piece.length}x ${world.states[world.cells[index]].name}`]);
        }
    });
    return [["floats in the air", pieces]];
}
