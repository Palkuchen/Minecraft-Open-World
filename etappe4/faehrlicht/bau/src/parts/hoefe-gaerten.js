import { buildBowsprit } from "./hoefe-gaerten/bowsprit.js";
import { buildLanternPond } from "./hoefe-gaerten/lantern-pond.js";
import { buildSkittleGarden } from "./hoefe-gaerten/skittle-garden.js";
import { buildTrainingYard } from "./hoefe-gaerten/training-yard.js";
import { buildWestGate } from "./hoefe-gaerten/west-gate.js";

/** Returns the places a player must be able to walk to. */
export function build(canvas) {
    return [buildTrainingYard, buildSkittleGarden, buildLanternPond, buildBowsprit, buildWestGate].flatMap((place) => place(canvas));
}
