const SPREADS = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, -1, 0]];

/** Still water must be closed in, otherwise it runs as soon as something next to it changes. */
export function checkWater(world) {
    const leaks = [];
    world.eachBlock(([x, y, z], state) => {
        const wet = (state.name === "water" && state.properties.level === "0") || state.properties.waterlogged === "true";
        if (wet && SPREADS.some(([dx, dy, dz]) => world.index(x + dx, y + dy, z + dz) >= 0 && world.at(x + dx, y + dy, z + dz).name === "air")) {
            leaks.push([[x, y, z], state.name]);
        }
    });
    return [["water runs out", leaks]];
}
