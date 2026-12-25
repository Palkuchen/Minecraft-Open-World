import { houseFrame } from "../../kit/house.js";
import { STYLES, fullBlock } from "../../kit/styles.js";
import { furnishChamber } from "./chart-chamber.js";
import { buildPilotFront } from "./pilot-front.js";
import { furnishHall } from "./pilot-hall.js";
import { furnishNooks } from "./pilot-nooks.js";
import { PILOT } from "./pilot-plan.js";
import { buildPilotRoof } from "./pilot-roof.js";
import { buildStern } from "./pilot-stern.js";
import { furnishStudy } from "./pilot-study.js";
import { buildTower } from "./pilot-tower.js";
import { buildPilotWalls } from "./pilot-walls.js";
import { buildPilotYard } from "./pilot-yard.js";
import { layRelief } from "./relief-table.js";

const FOUNDATION = 2;
const ROOF_HEIGHT = 10;

export function buildPilotHouse(canvas, house) {
    const { frame } = houseFrame(canvas, house);
    const style = { ...STYLES[house.style], wall: ["calcite"] };
    const { half, back, upper, eaves, opening } = PILOT;
    frame.fill([-half, -FOUNDATION, back], [half, -1, 0], "stone");
    frame.fill([-half, 0, back], [half, 0, 0], floorAt);
    frame.fill([-half, 1, back], [half, eaves + ROOF_HEIGHT, 0], "air");
    frame.fill([-half, upper, back], [half, upper, 0], (x) => (x % 3 === 0 ? `${style.frame}[axis=z]` : fullBlock(style.wood)));
    frame.fill([opening.from, upper, opening.back], [opening.to, upper, -1], "air");
    buildPilotWalls(frame, style);
    buildPilotRoof(frame, style);
    buildStern(frame, style);
    buildPilotFront(frame, style);
    layRelief(frame);
    const visits = [
        ...furnishHall(frame, style),
        ...furnishNooks(frame, style),
        ...furnishStudy(frame, style),
        ...furnishChamber(frame, style),
        ...buildTower(frame, style),
        ...buildPilotYard(frame, style),
    ];
    return visits.map(({ name, at }) => ({ name: `pilot house, ${name}`, at: frame.toWorld(...at) }));
}

/** Dark boards with a light border, like the deck of a ship. */
function floorAt(x, _, z) {
    const isBorder = Math.abs(x) >= PILOT.half - 1 || z >= -1 || z <= PILOT.back + 1;
    return isBorder ? "stripped_spruce_log[axis=z]" : "dark_oak_planks";
}
