import { HILL, LIGHTHOUSE } from "../../../entwurf/src/plan.js";
import { buildCellar } from "./leuchtturm/cellar.js";
import { buildFoot } from "./leuchtturm/foot.js";
import { buildLantern } from "./leuchtturm/lantern.js";
import { furnishRooms } from "./leuchtturm/rooms.js";
import { buildFlights } from "./leuchtturm/stairs.js";
import { buildTower } from "./leuchtturm/tower.js";

/** The landmark of the town: five rooms on a winding stair, a gallery and one pane of glass for each land. */
export function build(canvas) {
    const frame = canvas.facing("south", [LIGHTHOUSE.x, HILL.ground, LIGHTHOUSE.z]);
    buildTower(frame);
    buildFoot(frame);
    const cellar = buildCellar(frame);
    const lantern = buildLantern(frame);
    buildFlights(frame);
    const rooms = furnishRooms(frame);
    return [...rooms, ...cellar, ...lantern].map(({ name, at }) => ({ name: `lighthouse, ${name}`, at: frame.toWorld(...at) }));
}
