/** A small place with its own floor. Pieces are built one by one, each whole or not at all. */
export class Yard {
    constructor(site, { name, middle: [x, z], half: [halfX, halfZ], facing = "south" }) {
        this.site = site;
        this.name = name;
        this.facing = facing;
        const isTurned = facing === "east" || facing === "west";
        const [reachX, reachZ] = isTurned ? [halfZ, halfX] : [halfX, halfZ];
        this.box = { west: x - reachX, east: x + reachX, north: z - reachZ, south: z + reachZ };
        this.middle = [x, z];
        this.half = [halfX, halfZ];
    }

    cells() {
        const { west, east, north, south } = this.box;
        const cells = [];
        for (let x = west; x <= east; x++) {
            for (let z = north; z <= south; z++) {
                cells.push([x, z]);
            }
        }
        return cells;
    }

    /** Levels the ground and tells whether there is room at all. */
    open() {
        const { site } = this;
        const cells = this.cells();
        const heights = cells.map(([x, z]) => site.ground(x, z));
        const hasRoom = cells.every(([x, z]) => site.isOpen(x, z) && site.isSoil(x, z) && !site.isSecret(x, z));
        this.ground = Math.min(...heights);
        if (!hasRoom || Math.max(...heights) - this.ground > 2) {
            return false;
        }
        site.flatten(this.box, this.ground);
        return true;
    }

    /** `make` writes into a frame whose origin is the floor in the middle. */
    put(make) {
        const draft = this.site.draft();
        const [x, z] = this.middle;
        make(draft.facing(this.facing, [x, this.ground, z]));
        this.site.build(draft);
    }

    /** Changes the floor itself. */
    floor(paint) {
        const [halfX, halfZ] = this.half;
        this.put((frame) => {
            for (let x = -halfX; x <= halfX; x++) {
                for (let z = -halfZ; z <= halfZ; z++) {
                    const state = paint(x, z);
                    if (state) {
                        frame.set(x, 0, z, state);
                    }
                }
            }
        });
    }

    toWorld(x, z) {
        const [middleX, middleZ] = this.middle;
        const turned = { south: [x, z], west: [-z, x], north: [-x, -z], east: [z, -x] }[this.facing];
        return [middleX + turned[0], middleZ + turned[1]];
    }

    /** The cell in the gap of the fence. */
    front() {
        return this.toWorld(0, this.half[1]);
    }

    /** Keeps trees and tall plants out. */
    close(at) {
        this.cells().forEach(([x, z]) => this.site.claim(x, z));
        const [x, z] = this.toWorld(...at);
        return { name: this.name, at: [x, this.ground + 1, z] };
    }
}
