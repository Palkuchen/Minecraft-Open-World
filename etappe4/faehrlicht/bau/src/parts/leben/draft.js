import { Canvas } from "../../core/canvas.js";

const EARTH = /^(grass_block|dirt|moss_block|sand)$/;
const SIDES = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

/** An object on trial. It collects its blocks and is built only if every one of them has room. */
export class Draft extends Canvas {
    constructor(site) {
        super(site.canvas.world, site.canvas.part, site.canvas.ownerAt);
        this.site = site;
        this.cells = new Map();
        this.loose = new Set();
    }

    set(x, y, z, state) {
        this.cells.set(`${x},${y},${z}`, [x, y, z, state]);
    }

    get(x, y, z) {
        const cell = this.cells.get(`${x},${y},${z}`);
        return cell ? this.world.data.parse(cell[3]) : this.world.at(x, y, z);
    }

    /** Leaves may be left out where something else stands. */
    leaf(x, y, z, state) {
        const key = `${x},${y},${z}`;
        if (!this.cells.has(key)) {
            this.cells.set(key, [x, y, z, state]);
            this.loose.add(key);
        }
    }

    hasRoom([x, y, z]) {
        const { name } = this.world.at(x, y, z);
        const isOpen = name === "air" || (EARTH.test(name) && y <= this.site.ground(x, z));
        return isOpen && this.site.canvas.allows(x, y, z);
    }

    columns() {
        return [...new Set([...this.cells.values()].map(([x, , z]) => `${x},${z}`))].map((key) => key.split(",").map(Number));
    }

    fits({ lost = 0.06, isWelcome = () => true } = {}) {
        let missing = 0;
        for (const [key, cell] of this.cells) {
            if (this.hasRoom(cell) && isWelcome(...cell)) {
                continue;
            }
            if (!this.loose.has(key)) {
                return false;
            }
            missing++;
        }
        return missing <= this.loose.size * lost;
    }

    build() {
        this.cells.forEach(([x, y, z, state], key) => {
            if (!this.loose.has(key) || this.hasRoom([x, y, z])) {
                this.site.canvas.set(x, y, z, state);
            }
        });
    }

    /** Drops everything that would not hang together with the first block, the foot of the trunk. */
    prune() {
        const reached = new Set([...this.cells.keys()].slice(0, 1));
        const queue = [...reached];
        for (let next = 0; next < queue.length; next++) {
            const [x, y, z] = this.cells.get(queue[next]);
            for (const [dx, dy, dz] of SIDES) {
                const key = `${x + dx},${y + dy},${z + dz}`;
                const cell = this.cells.get(key);
                if (cell && !reached.has(key) && (!this.loose.has(key) || this.hasRoom(cell))) {
                    reached.add(key);
                    queue.push(key);
                }
            }
        }
        for (const key of [...this.cells.keys()]) {
            if (!reached.has(key)) {
                this.cells.delete(key);
                this.loose.delete(key);
            }
        }
    }
}
