import { houseFrame } from "../../kit/house.js";
import { STYLES, fullBlock } from "../../kit/styles.js";
import { buildStoreFront } from "./store-front.js";
import { furnishStoreHall } from "./store-hall.js";
import { buildHoist } from "./store-hoist.js";
import { furnishLockers } from "./store-lockers.js";
import { furnishLoft } from "./store-loft.js";
import { furnishOffice } from "./store-office.js";
import { STORE } from "./store-plan.js";
import { buildStoreRoof } from "./store-roof.js";
import { buildStoreWalls } from "./store-walls.js";
import { buildStoreYard } from "./store-yard.js";

const FOUNDATION = 2;
const ROOF_HEIGHT = 13;

export function buildWarehouse(canvas, house) {
    const { frame } = houseFrame(canvas, house);
    const style = STYLES[house.style];
    /** Inside, lighter woods than in the walls. */
    const inside = { ...style, wood: "oak", frame: "stripped_spruce_log" };
    const { half, back, upper, eaves, well } = STORE;
    frame.fill([-half, -FOUNDATION, back], [half, -1, 0], "stone");
    frame.fill([-half, 0, back], [half, 0, 0], floorAt);
    frame.fill([-half, 1, back], [half, eaves + ROOF_HEIGHT, 0], "air");
    frame.fill([-half, upper, back], [half, upper, 0], (x, _, z) => (z % 3 === 0 ? `${style.frame}[axis=x]` : fullBlock("spruce")));
    frame.fill([-well.half, upper, well.back], [well.half, upper, well.front], "air");
    buildStoreWalls(frame, style);
    buildStoreRoof(frame, style);
    buildStoreFront(frame, style);
    buildHoist(frame, style);
    const visits = [
        ...furnishStoreHall(frame, inside),
        ...furnishLockers(frame, inside),
        ...furnishOffice(frame, inside),
        ...furnishLoft(frame, inside),
        ...buildStoreYard(frame, style),
    ];
    return visits.map(({ name, at }) => ({ name: `warehouse, ${name}`, at: frame.toWorld(...at) }));
}

/** Flagstones where goods roll in, boards everywhere else. */
function floorAt(x, _, z) {
    const { gate, half } = STORE;
    const isLane = (z >= gate.from && z <= gate.to && x > -STORE.well.half) || Math.abs(x) <= 1 && z > gate.to;
    if (isLane) {
        return (x + z) % 3 === 0 ? "polished_andesite" : "stone_bricks";
    }
    return Math.abs(x) === half ? "stone_bricks" : "dark_oak_planks";
}
