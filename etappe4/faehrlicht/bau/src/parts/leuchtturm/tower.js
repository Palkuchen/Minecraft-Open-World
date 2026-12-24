import { OPPOSITE, SIDES, STOREYS, band, disc, inward, isRoom, roomReach } from "./shape.js";

export const TRIM = "polished_andesite";
const IVORY = { field: "calcite", course: "white_terracotta" };
const TERRACOTTA = { field: "orange_terracotta", course: "terracotta" };
const PLINTH_TOP = 3;
const WINDOW_SILL = [3, 2, 2, 2, 2];
const WINDOW_HEIGHT = 2;
/** The last flight passes the south window, so this one sits at the eyes of a climber. */
const STAIR_WINDOW = { storey: 4, side: "south", sill: 4 };

export function buildTower(frame) {
    STOREYS.forEach((storey, index) => {
        raiseWall(frame, storey, index);
        if (index < STOREYS.length - 1) {
            layCornice(frame, storey);
        }
    });
    STOREYS.forEach((storey, index) => cutWindows(frame, storey, index));
}

/** The block of a wall at this height inside its storey. */
export function wallBlock({ floor, ceiling, band: tone }, y) {
    const { field, course } = tone === "ivory" ? IVORY : TERRACOTTA;
    return y === floor + 1 || y === ceiling - 1 ? course : field;
}

function raiseWall(frame, storey, index) {
    const { floor, ceiling, radius } = storey;
    const isInside = isRoom(index);
    for (const [x, z] of disc(radius)) {
        const inside = isInside(x, z);
        frame.set(x, floor, z, inside ? floorBlock(isInside, x, z) : TRIM);
        for (let y = floor + 1; y < ceiling; y++) {
            frame.set(x, y, z, inside ? "air" : index === 0 && y <= PLINTH_TOP ? "stone_bricks" : wallBlock(storey, y));
        }
    }
}

function floorBlock(isInside, x, z) {
    const atWall = Object.values(SIDES).some(([dx, dz]) => !isInside(x + dx, z + dz));
    return atWall ? "dark_oak_planks" : "spruce_planks";
}

/** A ledge between two bands that throws a shadow on the lower one. */
function layCornice(frame, { ceiling, radius }) {
    for (const [x, z] of disc(radius)) {
        if (!isRoom(0)(x, z)) {
            frame.set(x, ceiling, z, TRIM);
        }
    }
    for (const [x, z] of band(radius, radius + 1)) {
        frame.set(x, ceiling, z, `${TRIM}_stairs[facing=${inward(x, z)},half=top]`);
    }
}

function cutWindows(frame, { floor, radius }, index) {
    for (const [side, [dx, dz]] of Object.entries(SIDES)) {
        if (index === 0 && side === "east") {
            continue;
        }
        const raised = index === STAIR_WINDOW.storey && side === STAIR_WINDOW.side;
        const outer = Math.floor(radius);
        buildWindow(frame.facing(side, [dx * outer, floor, dz * outer]), { sill: raised ? STAIR_WINDOW.sill : WINDOW_SILL[index], depth: outer - roomReach(index) });
    }
}

/** Seen from outside: a stone frame in front of the wall, the glass at the back of the niche. */
function buildWindow(view, { sill, depth }) {
    const top = sill + WINDOW_HEIGHT;
    view.fill([0, sill, -depth], [0, top - 1, 0], "air");
    view.fill([0, sill, 1 - depth], [0, top - 1, 1 - depth], "glass_pane");
    for (const [x, towards] of [[-1, "east"], [1, "west"]]) {
        view.fill([x, sill, 1], [x, top - 1, 1], "andesite_wall");
        view.set(x, top, 1, `${TRIM}_stairs[facing=${towards}]`);
        view.set(x, sill - 1, 1, `${TRIM}_stairs[facing=${towards},half=top]`);
    }
    view.set(0, top, 1, TRIM);
    view.set(0, sill - 1, 1, `${TRIM}_stairs[facing=${OPPOSITE.south},half=top]`);
}
