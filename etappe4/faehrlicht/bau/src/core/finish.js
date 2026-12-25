import { DIRECTIONS, isSturdy } from "./block-data.js";

const SIDES = ["north", "east", "south", "west"];
const OPPOSITE = { north: "south", south: "north", east: "west", west: "east" };
const LEFT = { north: "west", west: "south", south: "east", east: "north" };
const BURIES_GRASS = (state) => (state.opaque && !state.name.endsWith("_leaves")) || (state.name.endsWith("_slab") && state.properties.type !== "top") || (state.name.endsWith("_stairs") && state.properties.half === "bottom");
const TURNS_TO_DIRT = new Set(["grass_block", "podzol", "mycelium", "dirt_path", "farmland"]);

/** Works out what the game would work out when a player builds: joined fences, corner stairs, dirt under stone. */
export function finish(world) {
    const changes = [];
    world.eachBlock(([x, y, z], state) => {
        const next = finished(world, x, y, z, state);
        if (next) {
            changes.push([x, y, z, next]);
        }
    });
    changes.forEach((change) => world.set(...change));
    raiseWalls(world);
}

function finished(world, x, y, z, state) {
    if (TURNS_TO_DIRT.has(state.name) && BURIES_GRASS(world.at(x, y + 1, z))) {
        return "dirt";
    }
    if (state.name.endsWith("_stairs")) {
        return withProperties(state, { shape: stairShape(world, x, y, z, state) });
    }
    const joins = joiner(state.name);
    if (!joins) {
        return null;
    }
    const joined = SIDES.map((side) => {
        const [dx, , dz] = DIRECTIONS[side];
        const neighbour = world.at(x + dx, y, z + dz);
        return [side, joins(neighbour, side) || (isSturdy(neighbour, OPPOSITE[side]) && !NEVER_JOINED.has(neighbour.name))];
    });
    const word = state.name.endsWith("_wall") ? (yes) => (yes ? "low" : "none") : String;
    return withProperties(state, Object.fromEntries(joined.map(([side, yes]) => [side, word(yes)])));
}

const NEVER_JOINED = new Set(["pumpkin", "carved_pumpkin", "jack_o_lantern", "melon", "barrier"]);
const isPane = (name) => name.endsWith("glass_pane") || name.endsWith("_bars");
const isWall = (name) => name.endsWith("_wall");
const isFence = (name) => name.endsWith("_fence");
const gateAcross = ({ name, properties }, side) => name.endsWith("_fence_gate") && [LEFT[properties.facing], OPPOSITE[LEFT[properties.facing]]].includes(side);

function joiner(name) {
    if (isFence(name)) {
        return (neighbour, side) => (isFence(neighbour.name) && (neighbour.name === "nether_brick_fence") === (name === "nether_brick_fence")) || gateAcross(neighbour, side);
    }
    if (isWall(name)) {
        return (neighbour, side) => isWall(neighbour.name) || isPane(neighbour.name) || gateAcross(neighbour, side);
    }
    return isPane(name) ? (neighbour) => isPane(neighbour.name) || isWall(neighbour.name) : null;
}

export function withProperties(state, properties) {
    const pairs = Object.entries({ ...state.properties, ...properties }).map((pair) => pair.join("="));
    return pairs.length > 0 ? `${state.name}[${pairs}]` : state.name;
}

function stairShape(world, x, y, z, { properties: { facing, half } }) {
    const stairAt = (side) => {
        const [dx, , dz] = DIRECTIONS[side];
        const { name, properties } = world.at(x + dx, y, z + dz);
        return name.endsWith("_stairs") && properties.half === half ? properties.facing : null;
    };
    const across = (other) => other !== null && other !== facing && other !== OPPOSITE[facing];
    const mayTurn = (side) => stairAt(side) !== facing;
    const behind = stairAt(facing);
    if (across(behind) && mayTurn(OPPOSITE[behind])) {
        return behind === LEFT[facing] ? "outer_left" : "outer_right";
    }
    const before = stairAt(OPPOSITE[facing]);
    if (across(before) && mayTurn(before)) {
        return before === LEFT[facing] ? "inner_left" : "inner_right";
    }
    return "straight";
}

/** Wall posts depend on what stands on them, so this runs from top to bottom after the sides are known. */
function raiseWalls(world) {
    const walls = [];
    world.eachBlock((place, state) => {
        if (isWall(state.name)) {
            walls.push([place, state]);
        }
    });
    walls.reverse().forEach(([[x, y, z], state]) => {
        const above = world.at(x, y + 1, z);
        const sides = Object.fromEntries(SIDES.map((side) => {
            const covered = isSturdy(above, "down") || (isWall(above.name) && above.properties[side] !== "none");
            return [side, state.properties[side] !== "none" && covered ? "tall" : state.properties[side]];
        }));
        const straight = sides.north === sides.south && sides.east === sides.west && (sides.north === "none") !== (sides.east === "none");
        const loaded = isWall(above.name) ? above.properties.up === "true" : above.name !== "air" && !isSturdy(above, "down") && above.boxes.length > 0;
        world.set(x, y, z, withProperties(state, { ...sides, up: String(!straight || loaded) }));
    });
}
