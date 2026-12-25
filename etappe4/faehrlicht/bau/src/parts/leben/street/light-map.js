import { footprint } from "../../../../../entwurf/src/houses.js";
import { HOUSES } from "../../../../../entwurf/src/plan.js";
import { HOMES } from "../../../zones.js";

const BRIGHT = 10;
const TILE = 8;
const HIGHEST = 9;

const boxes = [...HOUSES, ...HOMES].map(footprint);
const isIndoors = (x, z) => boxes.some((box) => x >= box.west && x <= box.east && z >= box.north && z <= box.south);

/** Every light outside the houses. */
export class LightMap {
    constructor(world) {
        this.tiles = new Map();
        world.eachBlock(([x, y, z], { light }) => {
            if (light >= BRIGHT && !isIndoors(x, z)) {
                this.add(x, y, z);
            }
        });
    }

    add(x, y, z) {
        const key = `${Math.floor(x / TILE)},${Math.floor(z / TILE)}`;
        this.tiles.set(key, [...(this.tiles.get(key) ?? []), [x, y, z]]);
    }

    /** Distance along the ground to the next light above this floor. */
    distance(x, ground, z) {
        const [tileX, tileZ] = [Math.floor(x / TILE), Math.floor(z / TILE)];
        let nearest = Infinity;
        for (let dx = -2; dx <= 2; dx++) {
            for (let dz = -2; dz <= 2; dz++) {
                for (const [lightX, lightY, lightZ] of this.tiles.get(`${tileX + dx},${tileZ + dz}`) ?? []) {
                    if (lightY > ground && lightY <= ground + HIGHEST) {
                        nearest = Math.min(nearest, Math.hypot(lightX - x, lightZ - z));
                    }
                }
            }
        }
        return nearest;
    }
}
