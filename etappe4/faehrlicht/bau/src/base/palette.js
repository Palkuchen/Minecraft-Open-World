import { chance } from "../../../entwurf/src/noise.js";

/** Draft material to blocks. The tone comes from the draft, the grain of single blocks from here. */
const BLOCKS = {
    stone: ["stone", "stone", "andesite"],
    cliff: ["stone", "stone", "andesite", "stone", "cobblestone"],
    rock: ["andesite", "stone", "andesite", "tuff"],
    rockDark: ["tuff", "tuff", "andesite", "cobbled_deepslate"],
    paving: ["stone_bricks", "andesite", "stone_bricks", "polished_andesite", "stone"],
    pavingLight: ["polished_andesite", "polished_andesite", "smooth_stone", "stone_bricks"],
    pavingDark: ["tuff", "cobblestone", "andesite", "tuff_bricks"],
    pavingWarm: ["tuff_bricks", "andesite", "stone_bricks", "polished_tuff", "mud_bricks", "stone"],
    pavingMoss: ["mossy_cobblestone", "mossy_stone_bricks", "cobblestone", "moss_block"],
    trail: ["coarse_dirt", "packed_mud", "rooted_dirt", "coarse_dirt"],
    wall: ["stone_bricks", "stone_bricks", "andesite", "cracked_stone_bricks", "stone_bricks"],
    wallLight: ["polished_andesite", "stone_bricks", "stone_bricks", "andesite"],
    wallDark: ["tuff_bricks", "tuff_bricks", "polished_tuff", "tuff"],
    wallMoss: ["mossy_stone_bricks", "mossy_stone_bricks", "mossy_cobblestone", "stone_bricks"],
    step: ["polished_andesite", "polished_andesite", "smooth_stone"],
    leafGreen: ["oak_leaves", "azalea_leaves", "oak_leaves"],
    hedge: ["azalea_leaves", "oak_leaves", "flowering_azalea_leaves"],
    leafDark: ["spruce_leaves", "oak_leaves"],
    sand: ["sand"],
    water: ["water"],
    lamp: ["lantern"],
};
const GRAIN = 90;

export function blockFor(material, x, y, z) {
    const choices = BLOCKS[material];
    if (!choices) {
        throw new Error(`the shell has no block for ${material}`);
    }
    return choices[Math.floor(chance(x + y * 57, z, GRAIN) * choices.length)];
}
