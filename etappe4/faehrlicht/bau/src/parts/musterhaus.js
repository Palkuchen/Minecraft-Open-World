import { buildHouseShell, furnishHome } from "../kit/house.js";
import { SAMPLE_HOMES } from "../zones.js";

/** Two finished homes, one under a hull and one under a gable, as the model for all others. */
export function build(canvas) {
    return SAMPLE_HOMES.flatMap((home) => furnishHome(buildHouseShell(canvas, home, { ends: 1 }), home.id));
}
