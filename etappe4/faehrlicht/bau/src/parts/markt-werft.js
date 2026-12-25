import { buildCrane } from "./markt-werft/crane.js";
import { buildDeck } from "./markt-werft/deck.js";
import { buildHall } from "./markt-werft/hall.js";
import { buildHull } from "./markt-werft/hull.js";
import { buildScaffolds } from "./markt-werft/scaffold.js";
import { buildSlip } from "./markt-werft/slip.js";
import { buildClothStall } from "./markt-werft/stalls/cloth.js";
import { buildFishStall } from "./markt-werft/stalls/fish.js";
import { buildFruitStall } from "./markt-werft/stalls/fruit.js";
import { buildLanternStall } from "./markt-werft/stalls/lanterns.js";
import { buildMapStall } from "./markt-werft/stalls/maps.js";
import { buildTree } from "./markt-werft/tree.js";
import { furnishYard } from "./markt-werft/yard.js";

const STEPS = [
    buildDeck, buildTree, buildFishStall, buildFruitStall, buildClothStall, buildLanternStall, buildMapStall,
    buildSlip, buildHull, buildScaffolds, furnishYard, buildHall, buildCrane,
];

/** Market deck, shipyard and crane. Returns the places a player must be able to walk to. */
export function build(canvas) {
    return STEPS.flatMap((step) => step(canvas) ?? []);
}
