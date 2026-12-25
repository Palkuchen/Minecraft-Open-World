/** All measures here count from the middle of the tower, and from the ground up. */
export const STOREYS = [
    { floor: 0, ceiling: 7, radius: 7.5, band: "ivory" },
    { floor: 7, ceiling: 14, radius: 7, band: "terracotta" },
    { floor: 14, ceiling: 21, radius: 6.5, band: "ivory" },
    { floor: 21, ceiling: 28, radius: 5.8, band: "terracotta" },
    { floor: 28, ceiling: 36, radius: 5.4, band: "ivory" },
];
export const SIDES = { south: [0, 1], west: [-1, 0], north: [0, -1], east: [1, 0] };
const REACH = 13;
const AROUND = [-1, 0, 1].flatMap((dx) => [-1, 0, 1].map((dz) => [dx, dz]));

export function cellsWhere(holds) {
    const cells = [];
    for (let x = -REACH; x <= REACH; x++) {
        for (let z = -REACH; z <= REACH; z++) {
            if (holds(x, z)) {
                cells.push([x, z]);
            }
        }
    }
    return cells;
}

export const within = (radius) => (x, z) => Math.hypot(x, z) <= radius;
export const disc = (radius) => cellsWhere(within(radius));
export const band = (inner, outer) => cellsWhere((x, z) => within(outer)(x, z) && !within(inner)(x, z));

/** The room inside a wall that is closed at its corners as well. */
const roomInside = (radius) => (x, z) => AROUND.every(([dx, dz]) => within(radius)(x + dx, z + dz));

/** The outermost closed ring of a disc. */
export const rim = (radius) => cellsWhere((x, z) => within(radius)(x, z) && !roomInside(radius)(x, z));

const WIDE = roomInside(STOREYS[2].radius);
const NARROW = roomInside(STOREYS[4].radius);
const NARROW_FROM = 3;

export const isRoom = (storey) => (storey < NARROW_FROM ? WIDE : NARROW);
/** Distance from the middle to the last free cell in front of a window. */
export const roomReach = (storey) => (storey < NARROW_FROM ? 5 : 4);

/** The direction in which a block at this place looks at the middle. */
export function inward(x, z) {
    if (Math.abs(x) >= Math.abs(z)) {
        return x > 0 ? "west" : "east";
    }
    return z > 0 ? "north" : "south";
}

export const OPPOSITE = { north: "south", south: "north", east: "west", west: "east" };
