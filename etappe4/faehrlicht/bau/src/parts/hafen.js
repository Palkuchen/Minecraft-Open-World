import { buildBeacons } from "./hafen/beacons.js";
import { buildBoats } from "./hafen/boats.js";
import { buildCellar } from "./hafen/cellar.js";
import { buildFerry } from "./hafen/ferry.js";
import { buildFishingPier } from "./hafen/fishing-pier.js";
import { buildPier } from "./hafen/pier.js";
import { growSeabed } from "./hafen/seabed.js";

/** Everything on the water of the bay. The seabed comes last, because it only fills what is still water. */
export function build(canvas) {
    const steps = [buildPier, buildFerry, buildFishingPier, buildBoats, buildBeacons, buildCellar, growSeabed];
    return steps.flatMap((step) => step(canvas) ?? []);
}
