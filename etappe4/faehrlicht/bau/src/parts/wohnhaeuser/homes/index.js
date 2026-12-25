import { furnishBeekeeper } from "./beekeeper.js";
import { furnishCaptain } from "./captain.js";
import { furnishFishers } from "./fishers.js";
import { furnishGardener } from "./gardener.js";
import { furnishMapmaker } from "./mapmaker.js";
import { furnishModelBoats } from "./model-boats.js";
import { furnishMusician } from "./musician.js";
import { furnishRopemaker } from "./ropemaker.js";

const THEMES = {
    beekeeper: furnishBeekeeper,
    captain: furnishCaptain,
    fishers: furnishFishers,
    gardener: furnishGardener,
    mapmaker: furnishMapmaker,
    modelBoats: furnishModelBoats,
    musician: furnishMusician,
    ropemaker: furnishRopemaker,
};

/** Fills an open home and returns one place to stand on every floor. */
export function furnish(h) {
    return THEMES[h.plan.theme](h).map(({ name, at }) => ({ name, at: h.frame.toWorld(...at) }));
}
