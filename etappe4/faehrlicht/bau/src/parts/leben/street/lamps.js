import { LEVELS } from "../../../../../entwurf/src/plan.js";
import { isStreet, levelAt } from "../../../../../entwurf/src/relief.js";
import { chance } from "../../../../../entwurf/src/noise.js";
import { besideStreet, isWalkway, lengthOf, towardsStreet } from "./arc.js";
import { MASTS, bollard } from "./masts.js";

const SPACING = 11;
const FAR = 6.5;
const TOO_CLOSE = 7;
const SHIFTS = [0, 1, -1, 2, -2, 3, -3];
const KERBS = [4.4, 3.8, 3];
const SEARCH = 6;
const LAMP_HEIGHT = 5;
const MIN_SHARE = 1;
const NEIGHBOUR = 5;

/** Masts stand along the kerbs, left and right in turn. Dark spots that remain get one more. */
export class StreetLamps {
    constructor(site, lights) {
        this.site = site;
        this.lights = lights;
    }

    build() {
        LEVELS.forEach((_, index) => this.line(index));
        this.fillDarkSpots();
    }

    line(index) {
        const length = lengthOf(index);
        for (let step = Math.ceil(-length / SPACING); step <= length / SPACING; step++) {
            const along = step * SPACING + (chance(step, index, 701) - 0.5) * 2;
            const side = step % 2 === 0 ? 1 : -1;
            const spots = KERBS.flatMap((kerb) => SHIFTS.map((shift) => besideStreet(index, along + shift, side * kerb)));
            spots.some(([x, z]) => this.raise(index, x, z, TOO_CLOSE));
        }
    }

    raise(index, x, z, gap = 0, make = MASTS[index]) {
        const { site } = this;
        const { ground } = LEVELS[index];
        if (levelAt(x, z) !== index || site.ground(x, z) !== ground || isWalkway(x, z) || (make !== bollard && site.isOnAxis(x, z)) || this.lights.distance(x, ground, z) < gap) {
            return false;
        }
        const draft = site.draft();
        make(draft.facing(towardsStreet(index, x, z), [x, ground, z]));
        if (!site.build(draft)) {
            return false;
        }
        this.lights.add(x, ground + (make === bollard ? 2 : LAMP_HEIGHT), z);
        return true;
    }

    fillDarkSpots() {
        const dark = this.darkSpots();
        while (dark.length > 0) {
            const [x, z, index] = dark[0];
            const spots = [];
            for (let dx = -SEARCH; dx <= SEARCH; dx++) {
                for (let dz = -SEARCH; dz <= SEARCH; dz++) {
                    const share = Math.hypot(dx, dz) > SEARCH ? 0 : dark.filter(([otherX, otherZ, other]) => other === index && Math.hypot(otherX - x - dx, otherZ - z - dz) <= FAR).length;
                    if (share >= MIN_SHARE) {
                        spots.push([share - (isStreet(x + dx, z + dz) ? 6 : 0), x + dx, z + dz]);
                    }
                }
            }
            spots.sort((a, b) => b[0] - a[0]);
            [MASTS[index], bollard].some((make) => spots.some(([, spotX, spotZ]) => this.raise(index, spotX, spotZ, NEIGHBOUR, make)));
            const rest = dark.slice(1).filter(([otherX, otherZ, other]) => this.lights.distance(otherX, LEVELS[other].ground, otherZ) > FAR);
            dark.splice(0, dark.length, ...rest);
        }
    }

    darkSpots() {
        const found = [];
        for (let x = -165; x <= -18; x++) {
            for (let z = -142; z <= 142; z++) {
                const index = levelAt(x, z);
                if (index >= 0 && isStreet(x, z) && this.lights.distance(x, LEVELS[index].ground, z) > FAR) {
                    found.push([x, z, index]);
                }
            }
        }
        return found;
    }
}
