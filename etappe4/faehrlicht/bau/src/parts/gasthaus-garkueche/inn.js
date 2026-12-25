import { STYLES, fullBlock } from "../../kit/styles.js";
import { houseFrame } from "../../kit/house.js";
import { furnishGallery } from "./inn-gallery.js";
import { furnishGuestRooms } from "./inn-guest-rooms.js";
import { furnishTaproom } from "./inn-taproom.js";
import { furnishKitchen } from "./inn-kitchen.js";
import { buildFront } from "./inn-front.js";
import { buildInnRoof } from "./inn-roof.js";
import { buildInnWalls } from "./inn-walls.js";
import { buildInnYard } from "./inn-yard.js";
import { INN } from "./inn-plan.js";
import { buildTerrace } from "./inn-terrace.js";

export function buildInn(canvas, house) {
    const { frame } = houseFrame(canvas, house);
    const style = STYLES[house.style];
    const { half, back, upper, eaves } = INN;
    frame.fill([-half, -2, back], [half, -1, 0], "stone");
    frame.fill([-half, 0, back], [half, 0, 0], fullBlock("spruce"));
    frame.fill([-half, 1, back], [half, eaves + 14, 0], "air");
    frame.fill([-half, upper, back], [half, upper, 0], (x) => frameBeam(x, style));
    buildInnWalls(frame, style);
    buildInnRoof(frame, style);
    buildFront(frame, style);
    const visits = [
        ...furnishTaproom(frame, style),
        ...furnishKitchen(frame, style),
        ...furnishGallery(frame, style),
        ...furnishGuestRooms(frame, style),
        ...buildTerrace(frame, style),
        ...buildInnYard(frame, style),
    ];
    return visits.map(({ name, at }) => ({ name: `inn, ${name}`, at: frame.toWorld(...at) }));
}

/** Beams and boards of the upper floor, visible from below. */
function frameBeam(x, style) {
    return x % 3 === 0 ? "stripped_spruce_log[axis=z]" : fullBlock(style.wood);
}
