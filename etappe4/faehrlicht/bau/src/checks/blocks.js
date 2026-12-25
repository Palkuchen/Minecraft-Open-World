const CHANGES_BY_ITSELF = /^(sugar_cane|bamboo.*|cave_vines.*|weeping_vines.*|twisting_vines.*|vine|kelp.*|wheat|carrots|potatoes|beetroots|farmland|snow|ice|fire|soul_fire|.*_sapling|sweet_berry_bush|cactus|turtle_egg|.*concrete_powder|infested_.*|budding_amethyst|(exposed_|weathered_|oxidized_)?(cut_copper.*|copper_.*|chiseled_copper))$/;
const LIVING_CORAL = /^(tube|brain|bubble|fire|horn)_coral/;
const NEEDS_EXTRA_DATA = /^(.*chest|.*_banner|.*_sign|.*_head|.*_skull|conduit|.*shulker_box|decorated_pot|bell|enchanting_table|.*portal.*|end_gateway|beacon|spawner)$/;
const SETS_SPAWN = /_bed$|^respawn_anchor$/;

/** Blocks that grow, melt or fall on a running server, or that a client cannot draw from the map alone. */
export function checkBlocks(world) {
    const rules = { "changes by itself": CHANGES_BY_ITSELF, "living coral": LIVING_CORAL, "needs extra data": NEEDS_EXTRA_DATA, "sets the respawn point": SETS_SPAWN };
    const found = Object.fromEntries(Object.keys(rules).map((rule) => [rule, []]));
    const mortal = [];
    world.eachBlock((place, { name, properties }) => {
        for (const [rule, pattern] of Object.entries(rules)) {
            if (pattern.test(name)) {
                found[rule].push([place, name]);
            }
        }
        if (name.endsWith("_leaves") && properties.persistent !== "true") {
            mortal.push([place, name]);
        }
    });
    return [...Object.entries(found), ["leaves without persistent", mortal]];
}
