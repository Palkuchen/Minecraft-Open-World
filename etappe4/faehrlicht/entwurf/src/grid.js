const AIR = 0;

export class Grid {
    constructor(bounds) {
        this.bounds = bounds;
        this.width = bounds.east - bounds.west + 1;
        this.depth = bounds.south - bounds.north + 1;
        this.height = bounds.top - bounds.bottom + 1;
        this.cells = new Uint8Array(this.width * this.depth * this.height);
    }

    index(x, y, z) {
        const { west, east, north, south, bottom, top } = this.bounds;
        if (x < west || x > east || z < north || z > south || y < bottom || y > top) {
            return -1;
        }
        return ((y - bottom) * this.depth + (z - north)) * this.width + (x - west);
    }

    get(x, y, z) {
        const index = this.index(x, y, z);
        return index < 0 ? AIR : this.cells[index];
    }

    set(x, y, z, material) {
        const index = this.index(x, y, z);
        if (index >= 0) {
            this.cells[index] = material;
        }
    }

    setIfAir(x, y, z, material) {
        if (this.get(x, y, z) === AIR) {
            this.set(x, y, z, material);
        }
    }

    fill(x0, y0, z0, x1, y1, z1, material) {
        for (let y = Math.min(y0, y1); y <= Math.max(y0, y1); y++) {
            for (let z = Math.min(z0, z1); z <= Math.max(z0, z1); z++) {
                for (let x = Math.min(x0, x1); x <= Math.max(x0, x1); x++) {
                    this.set(x, y, z, material);
                }
            }
        }
    }

    disc(centerX, y, centerZ, radius, material) {
        const reach = Math.ceil(radius);
        for (let dz = -reach; dz <= reach; dz++) {
            for (let dx = -reach; dx <= reach; dx++) {
                if (Math.hypot(dx, dz) <= radius) {
                    this.set(centerX + dx, y, centerZ + dz, material);
                }
            }
        }
    }

    ring(centerX, y, centerZ, radius, material) {
        const reach = Math.ceil(radius);
        for (let dz = -reach; dz <= reach; dz++) {
            for (let dx = -reach; dx <= reach; dx++) {
                const distance = Math.hypot(dx, dz);
                if (distance <= radius && distance > radius - 1.1) {
                    this.set(centerX + dx, y, centerZ + dz, material);
                }
            }
        }
    }
}
