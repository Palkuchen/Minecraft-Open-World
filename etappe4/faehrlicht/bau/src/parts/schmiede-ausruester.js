import { HOUSES } from "../../../entwurf/src/plan.js";
import { houseFrame } from "../kit/house.js";
import { buildOutfitter } from "./schmiede-ausruester/outfitter.js";
import { buildSmithy } from "./schmiede-ausruester/smithy.js";

const houseCalled = (id) => HOUSES.find((house) => house.id === id);

/** The open smithy and the outfitter next to it. Returns the places a player must be able to walk to. */
export function build(canvas) {
    return [
        ...buildSmithy(houseFrame(canvas, houseCalled("schmiede")).frame),
        ...buildOutfitter(canvas, houseCalled("ausruester")),
    ];
}
