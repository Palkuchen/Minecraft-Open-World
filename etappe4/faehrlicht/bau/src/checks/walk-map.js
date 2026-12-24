import { DIRECTIONS } from "../core/block-data.js";

const HALF_WIDTH = 0.3;
const BODY = 1.8;
const STEP = 0.6;
const DROP = 1.1;
const SIDES = [[1, 0], [-1, 0], [0, 1], [0, -1]];
const OPENS = /(_door|_fence_gate)$/;
const PRECISION = 1000;

/** Where a player can walk without jumping. Uses the real shapes of the blocks, doors count as open. */
export class WalkMap {
    constructor(world) {
        this.world = world;
        this.levels = new Map();
    }

    boxesAt(x, y, z) {
        const state = this.world.at(x, y, z);
        return OPENS.test(state.name) ? [] : state.boxes;
    }

    /** Is the body of a player free who stands in the middle of a cell? */
    fits(x, feet, z) {
        for (let y = Math.floor(feet) - 1; y <= Math.floor(feet + BODY); y++) {
            for (const { min, max } of this.boxesAt(x, y, z)) {
                const beside = max[0] <= 0.5 - HALF_WIDTH || min[0] >= 0.5 + HALF_WIDTH || max[2] <= 0.5 - HALF_WIDTH || min[2] >= 0.5 + HALF_WIDTH;
                if (!beside && y + max[1] > feet + 0.001 && y + min[1] < feet + BODY) {
                    return false;
                }
            }
        }
        return true;
    }

    /** Heights on which one can stand in this cell, from the lowest to the highest. */
    floors(x, z, from, to) {
        const heights = new Set();
        for (let y = Math.floor(from) - 1; y <= Math.floor(to); y++) {
            for (const { max } of this.boxesAt(x, y, z)) {
                const height = Math.round((y + max[1]) * PRECISION) / PRECISION;
                if (height >= from && height <= to) {
                    heights.add(height);
                }
            }
        }
        return [...heights].filter((height) => this.fits(x, height, z));
    }

    explore([x, y, z]) {
        const queue = this.floors(x, z, y - 1, y + 1).map((height) => [x, height, z]);
        queue.forEach((place) => this.remember(place));
        for (let next = 0; next < queue.length; next++) {
            const [fromX, height, fromZ] = queue[next];
            for (const [dx, dz] of SIDES) {
                for (const other of this.floors(fromX + dx, fromZ + dz, height - DROP, height + this.climb(fromX, height, fromZ, dx, dz))) {
                    const place = [fromX + dx, other, fromZ + dz];
                    if (this.remember(place)) {
                        queue.push(place);
                    }
                }
            }
        }
    }

    /** A stair block is climbed in two half steps, except from its high back. */
    climb(x, height, z, dx, dz) {
        const { name, properties } = this.world.at(x + dx, Math.floor(height + 0.01), z + dz);
        if (!name.endsWith("_stairs") || properties.half !== "bottom") {
            return STEP;
        }
        const [upX, , upZ] = DIRECTIONS[properties.facing];
        return dx === -upX && dz === -upZ ? STEP : STEP + 0.5;
    }

    remember([x, height, z]) {
        const key = `${x},${z}`;
        const known = this.levels.get(key) ?? this.levels.set(key, []).get(key);
        if (known.includes(height)) {
            return false;
        }
        known.push(height);
        return true;
    }

    reaches(x, y, z, reach) {
        for (let dx = -reach; dx <= reach; dx++) {
            for (let dz = -reach; dz <= reach; dz++) {
                if (this.levels.get(`${x + dx},${z + dz}`)?.some((height) => Math.abs(height - y) <= 1)) {
                    return true;
                }
            }
        }
        return false;
    }
}
