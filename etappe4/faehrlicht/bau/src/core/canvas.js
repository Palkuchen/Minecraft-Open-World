const QUARTER = { south: "west", west: "north", north: "east", east: "south" };
const TURNS = { south: 0, west: 1, north: 2, east: 3 };
const SIDE_KEYS = ["north", "east", "south", "west"];

/** The name of the owner of everything no part claims. */
const SHELL = "rohbau";

class Brush {
    isAir(x, y, z) {
        return this.get(x, y, z).name === "air";
    }

    setIfAir(x, y, z, state) {
        if (this.isAir(x, y, z)) {
            this.set(x, y, z, state);
        }
    }

    /** Both corners are included. `state` may be a function of the position. */
    fill([x0, y0, z0], [x1, y1, z1], state) {
        for (let y = Math.min(y0, y1); y <= Math.max(y0, y1); y++) {
            for (let z = Math.min(z0, z1); z <= Math.max(z0, z1); z++) {
                for (let x = Math.min(x0, x1); x <= Math.max(x0, x1); x++) {
                    this.set(x, y, z, typeof state === "function" ? state(x, y, z) : state);
                }
            }
        }
    }
}

/** The only way for a part to write. Blocks outside its own area are dropped and counted. */
export class Canvas extends Brush {
    constructor(world, part, ownerAt) {
        super();
        this.world = world;
        this.part = part;
        this.ownerAt = ownerAt;
        this.dropped = [];
    }

    allows(x, y, z) {
        return this.ownerAt(x, y, z) === this.part;
    }

    set(x, y, z, state) {
        if (this.allows(x, y, z)) {
            this.world.set(x, y, z, state);
        } else if (this.world.id(state) !== this.world.id(this.get(x, y, z).text)) {
            this.dropped.push([x, y, z, state]);
        }
    }

    get(x, y, z) {
        return this.world.at(x, y, z);
    }

    /** A view whose front looks south at local z = 0. x grows to the east, the building lies at negative z. */
    facing(direction, [x, y, z]) {
        return new Frame(this, TURNS[direction], [x, y, z]);
    }
}

const NATURAL = /^(air|water|grass_block|dirt|moss_block|sand|.*_leaves)$/;

/** Plants and small things may stand anywhere on the shell, but never replace masonry or streets. */
export class LifeCanvas extends Canvas {
    allows(x, y, z) {
        return this.ownerAt(x, y, z) === SHELL && NATURAL.test(this.get(x, y, z).name);
    }
}

/** Adds to finished neighbours inside its boxes: it fills air and loose ground, never replaces what stands there. */
export class InfillCanvas extends Canvas {
    constructor(world, part, ownerAt, boxes) {
        super(world, part, ownerAt);
        this.boxes = boxes;
    }

    allows(x, y, z) {
        return this.boxes.some(({ west, east, north, south, bottom, top }) => x >= west && x <= east && z >= north && z <= south && y >= bottom && y <= top) && NATURAL.test(this.get(x, y, z).name);
    }
}

class Frame extends Brush {
    constructor(canvas, turns, origin) {
        super();
        this.canvas = canvas;
        this.turns = turns;
        this.origin = origin;
    }

    /** A frame inside this one, for example for the side wall of a house. */
    facing(direction, place) {
        return new Frame(this.canvas, (this.turns + TURNS[direction]) % 4, this.toWorld(...place));
    }

    toWorld(x, y, z) {
        let [turnedX, turnedZ] = [x, z];
        for (let turn = 0; turn < this.turns; turn++) {
            [turnedX, turnedZ] = [-turnedZ, turnedX];
        }
        return [this.origin[0] + turnedX, this.origin[1] + y, this.origin[2] + turnedZ];
    }

    set(x, y, z, state) {
        this.canvas.set(...this.toWorld(x, y, z), rotate(state, this.turns));
    }

    get(x, y, z) {
        return this.canvas.get(...this.toWorld(x, y, z));
    }
}

const rotated = new Map();

/** Turns a state clockwise by quarter turns. */
export function rotate(state, turns) {
    if (turns === 0 || !state.includes("[")) {
        return state;
    }
    const key = `${turns}${state}`;
    if (!rotated.has(key)) {
        let turned = state;
        for (let turn = 0; turn < turns; turn++) {
            turned = quarterTurn(turned);
        }
        rotated.set(key, turned);
    }
    return rotated.get(key);
}

function quarterTurn(state) {
    const [name, list] = state.slice(0, -1).split("[");
    const pairs = list.split(",").map((pair) => {
        const [key, value] = pair.split("=");
        if (key === "facing") {
            return `facing=${QUARTER[value] ?? value}`;
        }
        if (key === "axis" && value !== "y") {
            return `axis=${value === "x" ? "z" : "x"}`;
        }
        return SIDE_KEYS.includes(key) ? `${QUARTER[key]}=${value}` : pair;
    });
    return `${name}[${pairs.join(",")}]`;
}
