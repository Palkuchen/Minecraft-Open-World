import { DIRECTIONS, isSturdy } from "../core/block-data.js";

const FALLS = /^(sand|red_sand|gravel|suspicious_.*|.*anvil|dragon_egg|pointed_dripstone)$/;
const ON_SOIL = /^(short_grass|fern|dead_bush|short_dry_grass|tall_dry_grass|bush|firefly_bush|dandelion|poppy|blue_orchid|allium|azure_bluet|(red|orange|white|pink)_tulip|oxeye_daisy|cornflower|lily_of_the_valley|torchflower|pink_petals|wildflowers|leaf_litter|azalea|flowering_azalea|sunflower|lilac|rose_bush|peony|tall_grass|large_fern|pitcher_plant|closed_eyeblossom|open_eyeblossom)$/;
const SOIL = /^(grass_block|dirt|coarse_dirt|rooted_dirt|podzol|moss_block|pale_moss_block|mud|muddy_mangrove_roots|mycelium)$/;
const ON_FLOOR = /(_carpet|_pressure_plate|^torch|^soul_torch|^redstone_torch|candle|^flower_pot|^potted_.*|_door)$/;
const TWO_HIGH = /^(sunflower|lilac|rose_bush|peony|tall_grass|large_fern|pitcher_plant|.*_door)$/;

/** Lanterns, plants, torches and doors need the block that holds them. */
export function checkSupport(world) {
    const [loose, falling, halves] = [[], [], []];
    world.eachBlock(([x, y, z], state) => {
        const place = [x, y, z];
        const below = world.at(x, y - 1, z);
        if (FALLS.test(state.name) && below.boxes.length === 0 && y > world.bounds.bottom) {
            falling.push([place, state.name]);
        }
        if (TWO_HIGH.test(state.name) && !hasBothHalves(world, place, state)) {
            halves.push([place, state.text]);
        }
        if (!isHeld(world, place, state, below)) {
            loose.push([place, `${state.text} on ${below.name}`]);
        }
    });
    return [["falls down", falling], ["only half of it", halves], ["nothing holds it", loose]];
}

function hasBothHalves(world, [x, y, z], { name, properties }) {
    const other = world.at(x, y + (properties.half === "lower" ? 1 : -1), z);
    return other.name === name && other.properties.half !== properties.half;
}

function isHeld(world, [x, y, z], state, below) {
    const { name, properties } = state;
    if (name.endsWith("lantern") && name !== "sea_lantern" && name !== "jack_o_lantern") {
        const above = world.at(x, y + 1, z);
        return properties.hanging === "true" ? isSturdy(above, "down", true) || /chain$/.test(above.name) : isSturdy(below, "up", true);
    }
    if (properties.half === "upper") {
        return true;
    }
    if (ON_SOIL.test(name)) {
        return SOIL.test(below.name);
    }
    if (name === "lily_pad") {
        return below.name === "water";
    }
    if (name === "ladder" || name.endsWith("wall_torch") || (/(_button|^lever)$/.test(name) && properties.face === "wall")) {
        const [dx, , dz] = DIRECTIONS[properties.facing];
        return isSturdy(world.at(x - dx, y, z - dz), properties.facing);
    }
    return !ON_FLOOR.test(name) || (name.endsWith("_carpet") ? below.name !== "air" : isSturdy(below, "up", true));
}
