import { isWestRoad, onHill } from "../../../../entwurf/src/coast.js";
import { footprint } from "../../../../entwurf/src/houses.js";
import { AREAS, HILL, HOUSES, LEVELS, RESIDENT_SPOTS, SEA_LEVEL, STAIRS, stairSpan } from "../../../../entwurf/src/plan.js";
import { isStreet, levelAt } from "../../../../entwurf/src/relief.js";
import { groundAt } from "../../../../entwurf/src/terrain.js";
import { DIRECTIONS } from "../../core/block-data.js";
import { BASE, HOMES, SECRET_BOXES } from "../../zones.js";
import { Draft } from "./draft.js";

const SOIL = /^(grass_block|dirt|moss_block|coarse_dirt|rooted_dirt|podzol)$/;
const DOOR = { east: [1, 0], south: [0, 1], north: [0, -1] };
const DOOR_WAY = 16;
const LANDING = 4;
const SPOT_ROOM = 3;
const AXIS = { west: -165, east: -8, half: 9 };

/** What is where on the open ground, and which columns must stay free. */
export class Site {
    constructor(canvas) {
        this.canvas = canvas;
        this.free = new Set();
        this.taken = new Set();
        this.heights = new Map();
        this.paths = new Set();
        this.keepStairs();
        this.keepDoors();
        RESIDENT_SPOTS.forEach((spot) => this.keep(spot.x, spot.z, SPOT_ROOM));
    }

    keep(x, z, reach) {
        const [middleX, middleZ] = [Math.round(x), Math.round(z)];
        for (let dx = -reach; dx <= reach; dx++) {
            for (let dz = -reach; dz <= reach; dz++) {
                this.free.add(`${middleX + dx},${middleZ + dz}`);
            }
        }
    }

    keepStairs() {
        STAIRS.forEach((stair) => {
            const { west, east } = stairSpan(stair);
            for (let x = west - LANDING; x <= east + LANDING; x++) {
                for (let z = stair.z - stair.halfWidth - 1; z <= stair.z + stair.halfWidth + 1; z++) {
                    this.free.add(`${x},${z}`);
                }
            }
        });
        for (let x = HILL.x + 13; x <= HILL.x + HILL.radius + LANDING; x++) {
            for (let z = -4; z <= 4; z++) {
                this.free.add(`${x},${z}`);
            }
        }
    }

    /** From every door to the street, and three steps in front of every other door in town. */
    keepDoors() {
        for (const house of [...HOUSES, ...HOMES]) {
            const box = footprint(house);
            const [dx, dz] = DOOR[house.door ?? "east"];
            let [x, z] = [dx ? box.east + 1 : house.x, dz ? (dz > 0 ? box.south + 1 : box.north - 1) : house.z];
            for (let step = 0; step < DOOR_WAY && !isStreet(x, z); step++) {
                this.keep(x, z, 1);
                [x, z] = [x + dx, z + dz];
            }
        }
        this.canvas.world.eachBlock(([x, , z], { name, properties }) => {
            if ((name.endsWith("_door") && properties.half === "lower") || name.endsWith("_fence_gate")) {
                const [dx, , dz] = DIRECTIONS[properties.facing];
                for (let step = -3; step <= 3; step++) {
                    this.free.add(`${x + dx * step},${z + dz * step}`);
                }
            }
        });
    }

    ground(x, z) {
        return this.heights.get(`${x},${z}`) ?? groundAt(x, z);
    }

    level(x, z) {
        return levelAt(x, z);
    }

    nameAt(x, y, z) {
        return this.canvas.get(x, y, z).name;
    }

    owns(x, z) {
        return this.canvas.ownerAt(x, this.ground(x, z) + 1, z) === BASE;
    }

    isKept(x, z) {
        return this.free.has(`${x},${z}`);
    }

    isTaken(x, z) {
        return this.taken.has(`${x},${z}`);
    }

    isRoad(x, z, margin = 0) {
        return isStreet(x, z, margin) || (isWestRoad(x, z) && groundAt(x, z) > SEA_LEVEL);
    }

    isSoil(x, z) {
        return SOIL.test(this.nameAt(x, this.ground(x, z), z));
    }

    /** Nothing stands here and nothing is planned here. */
    isOpen(x, z) {
        return !this.isKept(x, z) && !this.isTaken(x, z) && this.owns(x, z) && this.nameAt(x, this.ground(x, z) + 1, z) === "air";
    }

    isSecret(x, z, margin = 0) {
        return SECRET_BOXES.some(({ west, east, north, south }) => x >= west - margin && x <= east + margin && z >= north - margin && z <= south + margin);
    }

    isOnHill(x, z) {
        return onHill(x, z);
    }

    /** The straight view from the pier to the lighthouse. */
    isOnAxis(x, z, margin = 0) {
        return x > AXIS.west && x < AXIS.east && Math.abs(z) <= AXIS.half + margin;
    }

    nearPlace(x, z, margin) {
        return AREAS.some((area) => LEVELS[area.level] && Math.hypot(x - area.x, z - area.z) < area.radius + margin);
    }

    claim(x, z, reach = 0) {
        for (let dx = -reach; dx <= reach; dx++) {
            for (let dz = -reach; dz <= reach; dz++) {
                this.taken.add(`${x + dx},${z + dz}`);
            }
        }
    }

    draft() {
        return new Draft(this);
    }

    /** Builds an object whole or not at all. */
    build(draft, options = {}) {
        const columns = draft.columns();
        const onGround = columns.filter(([x, z]) => [1, 2].some((up) => draft.cells.has(`${x},${this.ground(x, z) + up},${z}`)));
        const isBlocked = !options.force && onGround.some(([x, z]) => this.isKept(x, z) || this.isTaken(x, z));
        if (isBlocked || !draft.fits(options)) {
            return false;
        }
        draft.build();
        onGround.forEach(([x, z]) => this.claim(x, z));
        return true;
    }

    /** Lowers a patch to one height. Its edge becomes moss, so that no bare earth shows. */
    flatten({ west, east, north, south }, height, cover = "grass_block") {
        const inside = (x, z) => x >= west && x <= east && z >= north && z <= south;
        for (let x = west - 1; x <= east + 1; x++) {
            for (let z = north - 1; z <= south + 1; z++) {
                const ground = this.ground(x, z);
                if (ground <= height || !this.owns(x, z) || !this.isSoil(x, z)) {
                    continue;
                }
                if (!inside(x, z)) {
                    this.canvas.set(x, ground, z, "moss_block");
                    continue;
                }
                this.canvas.fill([x, height + 1, z], [x, ground, z], "air");
                this.canvas.set(x, height, z, cover);
                this.heights.set(`${x},${z}`, height);
            }
        }
    }
}
