import { OPPOSITE, SIDES, STOREYS, isRoom, roomReach } from "./shape.js";
import { wallBlock } from "./tower.js";

/** Cells of the winding way, clockwise and close to the wall. The last cell of a flight lies in the next floor. */
export const FLIGHTS = [
    [[4, 2], [4, 3], [3, 3], [3, 4], [2, 4], [1, 4], [0, 4]],
    [[-2, 4], [-3, 4], [-3, 3], [-4, 3], [-4, 2], [-4, 1], [-4, 0]],
    [[-4, -2], [-4, -3], [-3, -3], [-3, -4], [-2, -4], [-1, -4], [0, -4]],
    [[2, -3], [2, -2], [3, -2], [3, -1], [3, 0], [3, 1], [3, 2]],
    [[2, 3], [1, 3], [0, 3], [-1, 3], [-2, 3], [-2, 2], [-3, 2], [-3, 1]],
];
const HEADROOM = 3;
/** So many steps before the top the head reaches the ceiling. */
export const HOLE = 3;
const WOOD = "spruce";

const key = (x, z) => `${x},${z}`;
const facingOf = ([fromX, fromZ], [x, z]) => Object.keys(SIDES).find((side) => SIDES[side][0] === x - fromX && SIDES[side][1] === z - fromZ);

/** The direction of each step: as one leaves the step before. */
export function directions(path) {
    return path.map((cell, index) => (index === 0 ? facingOf(cell, path[1]) : facingOf(path[index - 1], cell)));
}

export function buildFlights(frame) {
    FLIGHTS.forEach((path, storey) => closePockets(frame, path, storey));
    FLIGHTS.forEach((path, storey) => layFlight(frame, path, STOREYS[storey].floor));
    FLIGHTS.forEach((path, storey) => fenceHole(frame, path, storey));
}

function layFlight(frame, path, floor) {
    directions(path).forEach((facing, index) => {
        const [x, z] = path[index];
        const y = floor + index + 1;
        frame.fill([x, y + 1, z], [x, y + HEADROOM, z], "air");
        frame.set(x, y, z, `${WOOD}_stairs[facing=${facing}]`);
        if (index > 0) {
            frame.set(x, y - 1, z, `${WOOD}_stairs[facing=${OPPOSITE[facing]},half=top]`);
        }
    });
}

/** Between a flight and the wall no gap may stay open. Below the top step the niche of the window stays. */
function closePockets(frame, path, storey) {
    const { floor, ceiling } = STOREYS[storey];
    const reach = roomReach(storey);
    const steps = new Set(path.slice(0, -1).map((cell) => key(...cell)));
    for (const [dx, dz] of Object.values(SIDES)) {
        const pocket = [-1, 0, 1].map((along) => [dx * reach + dz * along, dz * reach + dx * along]);
        if (!pocket.some(([x, z]) => steps.has(key(x - dx, z - dz)))) {
            continue;
        }
        for (const [x, z] of pocket) {
            for (let y = floor + 1; y < ceiling; y++) {
                const isNiche = frame.get(x + dx, y, z + dz).name === "glass_pane" || frame.isAir(x + dx, y, z + dz);
                frame.set(x, y, z, isNiche ? "air" : wallBlock(STOREYS[storey], y));
            }
        }
    }
}

function fenceHole(frame, path, storey) {
    const floor = STOREYS[storey].ceiling;
    const way = new Set(path.slice(-HOLE - 1).map((cell) => key(...cell)));
    const isOpen = storey + 1 < STOREYS.length ? isRoom(storey + 1) : () => false;
    for (const [x, z] of path.slice(-HOLE - 1, -1)) {
        for (const [dx, dz] of Object.values(SIDES)) {
            if (isOpen(x + dx, z + dz) && !way.has(key(x + dx, z + dz)) && Math.abs(x + dx) < roomReach(storey + 1) && Math.abs(z + dz) < roomReach(storey + 1)) {
                frame.set(x + dx, floor + 1, z + dz, `${WOOD}_fence`);
            }
        }
    }
}
