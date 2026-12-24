import { existsSync, readFileSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const CHECKOUTS = join(homedir(), ".cargo/git/checkouts");
const COMMIT = "55df667";
const PIXELS = 16;

function assetsFolder() {
    if (process.env.PUMPKIN_ASSETS) {
        return process.env.PUMPKIN_ASSETS;
    }
    const found = existsSync(CHECKOUTS) ? readdirSync(CHECKOUTS).filter((name) => name.startsWith("pumpkin-")).map((name) => join(CHECKOUTS, name, COMMIT, "assets")).find(existsSync) : undefined;
    if (!found) {
        throw new Error("Pumpkin's block list is missing: run etappe1/portal/scripts/setup.sh or set PUMPKIN_ASSETS");
    }
    return found;
}

function valuesOf({ type, values, min, max }) {
    if (type === "boolean") {
        return ["true", "false"];
    }
    return values ?? Array.from({ length: max - min + 1 }, (_, index) => String(min + index));
}

/** All blocks of the game version as Pumpkin knows them. */
export class BlockData {
    constructor(folder = assetsFolder()) {
        const { blocks, shapes } = JSON.parse(readFileSync(join(folder, "blocks.json"), "utf8"));
        const properties = new Map(JSON.parse(readFileSync(join(folder, "properties.json"), "utf8")).map((entry) => [entry.hash_key, { name: entry.serialized_name, values: valuesOf(entry) }]));
        this.shapes = shapes;
        this.blocks = new Map(blocks.map((block) => [block.name, { ...block, properties: (block.properties ?? []).map((key) => properties.get(key)) }]));
        this.parsed = new Map();
    }

    /** Completes a state with its default properties. Unknown names and values are errors. */
    parse(text) {
        if (!this.parsed.has(text)) {
            this.parsed.set(text, this.complete(text));
        }
        return this.parsed.get(text);
    }

    complete(text) {
        const [name, list] = text.replace("minecraft:", "").replace("]", "").split("[");
        const block = this.blocks.get(name);
        if (!block) {
            throw new Error(`unknown block ${text}`);
        }
        const wanted = new Map((list ? list.split(",") : []).map((pair) => pair.split("=")));
        let rest = block.default_state_id - block.states[0].id;
        const defaults = block.properties.toReversed().map(({ values }) => {
            const value = values[rest % values.length];
            rest = Math.floor(rest / values.length);
            return value;
        }).reverse();
        let index = 0;
        const properties = {};
        block.properties.forEach(({ name: key, values }, place) => {
            const fallback = key === "persistent" ? "true" : defaults[place];
            const value = wanted.get(key) ?? fallback;
            if (!values.includes(value)) {
                throw new Error(`${key}=${value} does not exist for ${name}`);
            }
            wanted.delete(key);
            properties[key] = value;
            index = index * values.length + values.indexOf(value);
        });
        if (wanted.size > 0) {
            throw new Error(`${name} has no ${[...wanted.keys()]}`);
        }
        const state = block.states[index];
        const pairs = Object.entries(properties).sort(([a], [b]) => (a < b ? -1 : 1)).map((pair) => pair.join("="));
        const boxes = state.collision_shapes.map((shape) => this.shapes[shape]);
        return {
            text: pairs.length > 0 ? `${name}[${pairs}]` : name,
            name,
            properties,
            boxes,
            support: state.support_shapes.map((shape) => this.shapes[shape]),
            opaque: state.opacity >= 15,
            full: boxes.length === 1 && boxes[0].min.every((edge) => edge === 0) && boxes[0].max.every((edge) => edge === 1),
            light: state.luminance,
            faces: new Map(),
        };
    }
}

export const DIRECTIONS = {
    east: [1, 0, 0],
    west: [-1, 0, 0],
    south: [0, 0, 1],
    north: [0, 0, -1],
    up: [0, 1, 0],
    down: [0, -1, 0],
};

/** True when a face is closed, so that fences join it and things hang on it. `center` asks only for the middle. */
export function isSturdy(state, direction, center = false) {
    const key = `${direction}${center}`;
    if (!state.faces.has(key)) {
        state.faces.set(key, !state.name.endsWith("_leaves") && faceIsCovered(state.support, direction, center));
    }
    return state.faces.get(key);
}

function faceIsCovered(boxes, direction, center) {
    const step = DIRECTIONS[direction];
    const axis = step.findIndex((part) => part !== 0);
    const touching = boxes.filter(({ min, max }) => (step[axis] > 0 ? max[axis] >= 1 : min[axis] <= 0));
    const [u, v] = [0, 1, 2].filter((other) => other !== axis);
    const [from, to] = center ? [7, 9] : [0, PIXELS];
    for (let a = from; a < to; a++) {
        for (let b = from; b < to; b++) {
            const [middleA, middleB] = [(a + 0.5) / PIXELS, (b + 0.5) / PIXELS];
            if (!touching.some(({ min, max }) => min[u] < middleA && max[u] > middleA && min[v] < middleB && max[v] > middleB)) {
                return false;
            }
        }
    }
    return true;
}
