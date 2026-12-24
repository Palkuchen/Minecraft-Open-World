const AIR = 0;

/** All blocks of the town. Equal states share one number. */
export class World {
    constructor(bounds, data) {
        this.bounds = bounds;
        this.data = data;
        this.width = bounds.east - bounds.west + 1;
        this.depth = bounds.south - bounds.north + 1;
        this.height = bounds.top - bounds.bottom + 1;
        this.cells = new Uint16Array(this.width * this.depth * this.height);
        this.states = [data.parse("air")];
        this.ids = new Map([["air", AIR]]);
    }

    id(text) {
        let id = this.ids.get(text);
        if (id === undefined) {
            const state = this.data.parse(text);
            id = this.ids.get(state.text) ?? this.states.push(state) - 1;
            this.ids.set(state.text, id);
            this.ids.set(text, id);
        }
        return id;
    }

    index(x, y, z) {
        const { west, east, north, south, bottom, top } = this.bounds;
        if (x < west || x > east || z < north || z > south || y < bottom || y > top) {
            return -1;
        }
        return ((y - bottom) * this.depth + (z - north)) * this.width + (x - west);
    }

    place(index) {
        const layer = this.width * this.depth;
        const inLayer = index % layer;
        return [(inLayer % this.width) + this.bounds.west, Math.floor(index / layer) + this.bounds.bottom, Math.floor(inLayer / this.width) + this.bounds.north];
    }

    at(x, y, z) {
        const index = this.index(x, y, z);
        return this.states[index < 0 ? AIR : this.cells[index]];
    }

    set(x, y, z, text) {
        if (![x, y, z].every(Number.isInteger)) {
            throw new Error(`not a block position: ${x} ${y} ${z}`);
        }
        const index = this.index(x, y, z);
        if (index >= 0) {
            this.cells[index] = this.id(text);
        }
    }

    /** Calls `visit` for every block that is not air. */
    eachBlock(visit) {
        this.cells.forEach((id, index) => {
            if (id !== AIR) {
                visit(this.place(index), this.states[id], index);
            }
        });
    }
}
