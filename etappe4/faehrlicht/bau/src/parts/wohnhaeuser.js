import { HOMES, SAMPLE_HOMES } from "../zones.js";
import { buildOuterChimney, buildSlimChimney, buildSmokingChimney, buildTwinChimney } from "./wohnhaeuser/chimneys.js";
import { buildCrossGable, buildDormer, buildShedDormer } from "./wohnhaeuser/gables.js";
import { buildGlasshouse, setHives } from "./wohnhaeuser/glasshouse.js";
import { buildLeanTo, buildPorch, buildVeranda } from "./wohnhaeuser/ground-floor.js";
import { furnish } from "./wohnhaeuser/homes/index.js";
import { fillClosedHome } from "./wohnhaeuser/lit-windows.js";
import { PLANS } from "./wohnhaeuser/plans.js";
import { buildShell, gardenOf, homeCanvas } from "./wohnhaeuser/shell.js";
import { buildBalcony, buildFlowerBoxes, buildOriel, buildOuterStair } from "./wohnhaeuser/upper-front.js";
import { buildPergola, hangLaundry, hangNet, layBoat, plantBeds, plantClimber, plantFence, plantHedge, plantKitchenGarden, putCrates } from "./wohnhaeuser/yard.js";

const FEATURES = {
    balcony: buildBalcony,
    beds: plantBeds,
    boat: layBoat,
    climber: plantClimber,
    crates: putCrates,
    crossGable: buildCrossGable,
    dormer: buildDormer,
    fence: plantFence,
    flowerBoxes: buildFlowerBoxes,
    glasshouse: buildGlasshouse,
    hedge: plantHedge,
    hives: setHives,
    kitchenGarden: plantKitchenGarden,
    laundry: hangLaundry,
    leanTo: buildLeanTo,
    net: hangNet,
    oriel: buildOriel,
    outerChimney: buildOuterChimney,
    outerStair: buildOuterStair,
    pergola: buildPergola,
    porch: buildPorch,
    shedDormer: buildShedDormer,
    slimChimney: buildSlimChimney,
    smokingChimney: buildSmokingChimney,
    twinChimney: buildTwinChimney,
    veranda: buildVeranda,
};

/** These may be cut short by a neighbour, everything else has to fit. */
const LOOSE = new Set(["beds", "climber", "crates", "fence", "hedge", "kitchenGarden"]);

/** The homes of the town: every one follows its own plan. Eight can be entered, the others only glow. */
export function build(canvas) {
    return HOMES.filter((home) => !SAMPLE_HOMES.includes(home)).flatMap((home) => buildHome(canvas, home));
}

function buildHome(canvas, home) {
    const plan = PLANS[home.id];
    const own = homeCanvas(canvas, home);
    const h = buildShell(own, home, plan);
    const garden = gardenOf(h);
    const places = plan.features.map(([name, options]) => FEATURES[name](LOOSE.has(name) ? garden : h, options));
    const doorstep = { name: `${home.id}, front door`, at: h.frame.toWorld(0, 1, 1) };
    const rooms = home.open ? furnish(h) : fillClosedHome(h);
    canvas.dropped.push(...own.dropped);
    const visits = [...places.filter((place) => place?.at), ...rooms];
    return [doorstep, ...visits.map(({ name, at }) => ({ name: `${home.id}, ${name}`, at }))];
}
