/** Small pieces for rooms. Every piece stands with its back to a wall at local z = -1 and looks south. */

export function hearth(frame, height) {
    frame.fill([-1, 1, 0], [1, 3, 0], "stone_bricks");
    frame.set(0, 1, 0, "campfire[lit=true,facing=south]");
    frame.set(0, 2, 0, "air");
    frame.set(0, 0, 0, "bricks");
    frame.set(-1, 3, 0, "stone_brick_stairs[facing=east]");
    frame.set(1, 3, 0, "stone_brick_stairs[facing=west]");
    frame.fill([0, 3, 0], [0, height, 0], "bricks");
    frame.set(-1, 4, 0, "air");
    frame.set(1, 4, 0, "air");
    frame.set(0, height + 1, 0, "brick_wall");
}

/** Built from wool and boards, because a real bed would move the respawn point. */
export function bed(frame, wood, color = "light_blue") {
    frame.set(0, 1, 0, `${wood}_stairs[facing=north]`);
    frame.set(0, 1, 1, `${color}_wool`);
    frame.set(0, 1, 2, `${color}_wool`);
    frame.set(0, 2, 1, "white_carpet");
    frame.set(0, 1, 3, `${wood}_trapdoor[facing=south,half=bottom,open=true]`);
}

export function table(frame, wood, length = 1) {
    for (let x = 0; x < length; x++) {
        frame.set(x, 1, 0, `${wood}_fence`);
        frame.set(x, 2, 0, `${wood}_pressure_plate`);
    }
}

export function chair(frame, wood, facing) {
    frame.set(0, 1, 0, `${wood}_stairs[facing=${facing}]`);
}

export function shelf(frame, wood, width, y = 3, things = ["potted_fern", "candle[candles=2]", "potted_cactus"]) {
    for (let x = 0; x < width; x++) {
        frame.set(x, y - 1, 0, `${wood}_slab[type=top]`);
        frame.set(x, y, 0, things[x % things.length]);
    }
}
