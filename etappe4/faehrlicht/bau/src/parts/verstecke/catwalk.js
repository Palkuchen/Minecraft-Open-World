const SIDES = [[1, 0], [-1, 0], [0, 1], [0, -1]];
const POST_EVERY = 3;
/** Two boards belong together when a step of this height lies between them. */
const STEP = 1;

/** Boards to walk on. Once all are laid, `rail` closes every open edge. */
export class Catwalk {
    constructor(canvas) {
        this.canvas = canvas;
        this.boards = [];
    }

    /** A board one can stand on. Without a state it is a roof or keel that is there already. */
    lay(x, y, z, state = null, { half = state?.includes("_slab") && !state.includes("type=top"), stair = state?.includes("_stairs") ?? false } = {}) {
        if (state) {
            this.canvas.set(x, y, z, state);
        }
        this.boards.push({ x, z, feet: half ? y + 0.5 : y + 1, stair });
    }

    layAll([x0, x1], y, [z0, z1], state) {
        for (let x = x0; x <= x1; x++) {
            for (let z = z0; z <= z1; z++) {
                this.lay(x, y, z, state);
            }
        }
    }

    leadsTo({ feet }, x, z) {
        return this.boards.some((other) => other.x === x && other.z === z && Math.abs(other.feet - feet) <= STEP);
    }

    /** `open` names the edges that stay free, `rope` the stretches with a rope instead of a bar. */
    rail(wood, { open = () => false, rope = () => false } = {}) {
        for (const board of this.boards) {
            const closed = SIDES.filter(([dx, dz]) => !this.leadsTo(board, board.x + dx, board.z + dz) && !open(board.x + dx, board.z + dz, board.feet));
            this.closeCorners(board, closed, wood);
            for (const [dx, dz] of closed) {
                const [x, z] = [board.x + dx, board.z + dz];
                this.closeEdge({ ...board, x, z }, dx, wood, rope(x, z));
            }
        }
    }

    /** Where two open edges meet, a post joins both rails. */
    closeCorners({ x, z, feet }, closed, wood) {
        for (const [dx] of closed.filter(([across]) => across !== 0)) {
            for (const [, dz] of closed.filter(([across]) => across === 0)) {
                this.canvas.setIfAir(x + dx, Math.floor(feet), z + dz, `${wood}_fence`);
            }
        }
    }

    closeEdge({ x, z, feet, stair }, dx, wood, isRope) {
        const y = Math.floor(feet);
        const isPost = stair || (x + z) % POST_EVERY === 0;
        if (this.canvas.get(x, y, z).text.includes("chain")) {
            return;
        }
        if (!this.canvas.isAir(x, y, z)) {
            if (this.canvas.isAir(x, y + 1, z)) {
                this.canvas.set(x, y + 1, z, `${wood}_fence`);
            }
            return;
        }
        if (isRope) {
            // A single rope is low enough to step on, so there are always two.
            const state = isPost ? `${wood}_fence` : `iron_chain[axis=${dx === 0 ? "x" : "z"}]`;
            this.canvas.fill([x, y, z], [x, y + 1, z], state);
        } else {
            this.canvas.set(x, y, z, `${wood}_fence`);
        }
        if (isPost && feet === y) {
            this.canvas.setIfAir(x, y - 1, z, `${wood}_fence`);
        }
    }
}
