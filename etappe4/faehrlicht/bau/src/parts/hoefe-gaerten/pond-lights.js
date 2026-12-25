const GLOWS = [[5, -2, "ochre"], [0, -2, "pearlescent"], [3, 3, "ochre"], [6, 0, "pearlescent"], [1, 4, "ochre"], [4, -4, "ochre"], [-1, 0, "ochre"], [7, -1, "ochre"], [2, -4, "verdant"]];
const RAFTS = [
    { cells: [[4, -2]], lights: ["lantern"] },
    { cells: [[1, -3], [1, -2]], lights: ["white_candle[candles=2,lit=true]", "lantern"] },
    { cells: [[6, 1]], lights: ["lantern"] },
    { cells: [[2, 4], [3, 4]], lights: ["lantern", "white_candle[candles=3,lit=true]"] },
    { cells: [[-1, -1]], lights: ["white_candle[candles=4,lit=true]"] },
    { cells: [[3, -4]], lights: ["white_candle[candles=3,lit=true]"] },
    { cells: [[6, -3]], lights: ["lantern"] },
];
const LILIES = [[5, -3], [5, 0], [0, 3], [-1, 3], [7, 0], [2, -2], [0, -4], [4, 4], [6, 4], [2, -5], [1, 5]];

/** Glowing stones below the surface, small rafts with lights on it. Each raft is tied to the floor. */
export function floatLights(canvas, { x, z, ground }, depthAt) {
    const isWater = (dx, dz) => depthAt(dx, dz) > 0 && canvas.get(x + dx, ground, z + dz).name === "water";
    GLOWS.filter(([dx, dz]) => isWater(dx, dz) && depthAt(dx, dz) === 2).forEach(([dx, dz, tone]) => canvas.set(x + dx, ground - 1, z + dz, `${tone}_froglight`));
    RAFTS.forEach(({ cells, lights }) => {
        const free = cells.filter(([dx, dz]) => isWater(dx, dz));
        free.forEach(([dx, dz], index) => {
            canvas.set(x + dx, ground, z + dz, "spruce_slab[type=top,waterlogged=true]");
            canvas.set(x + dx, ground + 1, z + dz, lights[index]);
            if (depthAt(dx, dz) === 2) {
                canvas.set(x + dx, ground - 1, z + dz, "iron_chain[axis=y,waterlogged=true]");
            }
        });
    });
    LILIES.filter(([dx, dz]) => isWater(dx, dz)).forEach(([dx, dz]) => canvas.setIfAir(x + dx, ground + 1, z + dz, "lily_pad"));
}
