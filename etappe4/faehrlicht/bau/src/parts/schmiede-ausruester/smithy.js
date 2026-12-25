import { buildForge } from "./forge.js";
import { buildSmithyFront } from "./smithy-front.js";
import { furnishHall } from "./smithy-hall.js";
import { buildSmithyRoof } from "./smithy-roof.js";
import { furnishChamber, furnishStore } from "./smithy-rooms.js";
import { buildSmithyShell } from "./smithy-shell.js";
import { buildYard } from "./smithy-yard.js";

export function buildSmithy(frame) {
    buildSmithyShell(frame);
    buildSmithyRoof(frame);
    buildForge(frame);
    furnishHall(frame);
    furnishChamber(frame);
    furnishStore(frame);
    buildSmithyFront(frame);
    buildYard(frame);
    const places = { "forge hall": [4, 1, -4], "smith's chamber": [-4, 1, -3], "ore store": [-4, 1, -9], "yard behind the smithy": [7, 1, -13], "place of the smith": [1, 1, 1] };
    return Object.entries(places).map(([name, place]) => ({ name: `smithy, ${name}`, at: frame.toWorld(...place) }));
}
