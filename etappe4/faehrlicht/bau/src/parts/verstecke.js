import { buildCrowsNest } from "./verstecke/crows-nest.js";
import { buildRoofPath } from "./verstecke/roof-path.js";
import { buildWellYard } from "./verstecke/well-yard.js";

/** Two hidden places of the lower town: the roof path to the crow's nest and the yard with the singing well. */
export function build(canvas) {
    const nest = buildCrowsNest(canvas);
    return [...buildRoofPath(canvas), nest, ...buildWellYard(canvas)];
}
