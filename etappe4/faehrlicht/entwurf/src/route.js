import { M, MATERIALS } from "./materials.js";
import { LEVELS } from "./plan.js";

const HEADROOM = 2;
const PASSABLE = MATERIALS.map(({ name, size }) => name === "air" || (size < 1 && name !== "post"));
const FLOORS_BARRED = new Set([M.water]);

/** Finds the ways a player can walk without jumping higher than one block. */
export class WalkMap {
    constructor(grid) {
        this.grid = grid;
        this.steps = new Int32Array(grid.cells.length).fill(-1);
        this.origin = new Int32Array(grid.cells.length).fill(-1);
    }

    isOpen(x, y, z) {
        return PASSABLE[this.grid.get(x, y, z)];
    }

    canStand(x, y, z) {
        const floor = this.grid.get(x, y - 1, z);
        const firm = !PASSABLE[floor] && !FLOORS_BARRED.has(floor);
        return firm && Array.from({ length: HEADROOM }, (_, lift) => this.isOpen(x, y + lift, z)).every(Boolean);
    }

    explore(start) {
        const queue = [start];
        this.steps[this.grid.index(...start)] = 0;
        for (let next = 0; next < queue.length; next++) {
            const [x, y, z] = queue[next];
            const from = this.grid.index(x, y, z);
            for (const [dx, dz] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
                for (const dy of [0, 1, -1]) {
                    const place = [x + dx, y + dy, z + dz];
                    const index = this.grid.index(...place);
                    const headFree = dy !== 1 || this.isOpen(x, y + HEADROOM, z);
                    if (index >= 0 && this.steps[index] < 0 && headFree && this.canStand(...place)) {
                        this.steps[index] = this.steps[from] + 1;
                        this.origin[index] = from;
                        queue.push(place);
                        break;
                    }
                }
            }
        }
        return queue.length;
    }

    /** Fewest steps to a free place close to the given one, or null. */
    nearest(x, y, z, reach = 3) {
        let best = null;
        for (let dx = -reach; dx <= reach; dx++) {
            for (let dz = -reach; dz <= reach; dz++) {
                for (let dy = -1; dy <= 1; dy++) {
                    const index = this.grid.index(x + dx, y + dy, z + dz);
                    if (index >= 0 && this.steps[index] >= 0 && (best === null || this.steps[index] < best)) {
                        best = this.steps[index];
                    }
                }
            }
        }
        return best;
    }
}

export function standingHeight({ level }) {
    return LEVELS[level].ground + 1;
}
