import { buildWall } from "../../kit/walls.js";
import { fullBlock } from "../../kit/styles.js";
import { BACK, BEAM, CROSS_BEAM, EAVES, HALF, PARTITION, POST, ROOM_WALL, STONE, STYLE, YARD_DOOR } from "./smithy-plan.js";

const FOUNDATION = 2;
const HEADROOM = 12;
const HALL_FLOOR = { rim: "polished_tuff", field: ["polished_andesite", "stone_bricks"] };
const SEED = 41;

export function buildSmithyShell(frame) {
    frame.fill([-HALF, -FOUNDATION, BACK], [HALF, 0, 0], "stone");
    frame.fill([-HALF, 1, BACK], [HALF, HEADROOM, 0], "air");
    layFloors(frame);
    const half = -BACK / 2;
    buildWall(frame.facing("east", [HALF, 0, BACK / 2]), { half, floors: 1, style: STYLE, seed: SEED });
    buildWall(frame.facing("west", [-HALF, 0, BACK / 2]), { half, floors: 1, style: STYLE, seed: SEED + 1 });
    buildWall(frame.facing("north", [0, 0, BACK]), { half: HALF, floors: 1, style: STYLE, seed: SEED + 2 });
    buildWall(frame.facing("south", [(-HALF + PARTITION) / 2, 0, 0]), { half: (HALF + PARTITION) / 2, floors: 1, style: STYLE, windows: false, seed: SEED + 3 });
    buildPartitions(frame);
    clearBackDoor(frame);
    openDoor(frame.facing("north", [YARD_DOOR, 0, BACK]));
}

/** No window where the partition meets the back wall and no shutters in front of the yard door. */
function clearBackDoor(frame) {
    frame.fill([PARTITION - 1, 2, BACK], [PARTITION + 1, EAVES - 2, BACK], STYLE.wall[0]);
    frame.fill([PARTITION - 1, 1, BACK - 1], [PARTITION + 1, EAVES - 2, BACK - 1], "air");
    frame.fill([YARD_DOOR - 2, 1, BACK - 1], [HALF, EAVES - 2, BACK - 1], "air");
}

function layFloors(frame) {
    frame.fill([PARTITION, 0, BACK], [HALF, 0, 0], (x, y, z) => {
        const isRim = x <= PARTITION + 1 || x >= HALF - 1 || z === 0 || z <= BACK + 1;
        return isRim ? HALL_FLOOR.rim : HALL_FLOOR.field[(((x - PARTITION) >> 1) + (z >> 1)) & 1];
    });
    frame.fill([-HALF, 0, ROOM_WALL], [PARTITION - 1, 0, 0], fullBlock("spruce"));
    frame.fill([-HALF, 0, BACK], [PARTITION - 1, 0, ROOM_WALL - 1], STONE);
}

/** One wall between hall and rooms, one between chamber and store. */
function buildPartitions(frame) {
    frame.fill([PARTITION, 1, BACK + 1], [PARTITION, EAVES, -1], (x, y) => (y === 1 ? STONE : y === EAVES - 1 ? CROSS_BEAM : STYLE.wall[0]));
    for (const z of [-1, ROOM_WALL, BACK + 1]) {
        frame.fill([PARTITION, 1, z], [PARTITION, EAVES - 1, z], POST);
    }
    frame.fill([-HALF + 1, 1, ROOM_WALL], [PARTITION - 1, EAVES + HEADROOM / 2 - 1, ROOM_WALL], (x, y) => (y === EAVES - 1 ? BEAM : STYLE.wall[0]));
    for (const z of [-2, -9]) {
        openDoor(frame.facing("east", [PARTITION, 0, z]));
    }
}

/** A door in a wall whose plane is local z = 0. */
function openDoor(wall) {
    wall.set(0, 0, 0, STONE);
    for (const [y, half] of [[1, "lower"], [2, "upper"]]) {
        wall.set(0, y, 0, `${STYLE.wood}_door[facing=north,half=${half}]`);
    }
    wall.set(0, 3, 0, fullBlock(STYLE.wood));
}
