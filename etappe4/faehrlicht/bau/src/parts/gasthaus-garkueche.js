import { HOUSES } from "../../../entwurf/src/plan.js";
import { buildCookshop } from "./gasthaus-garkueche/cookshop.js";
import { buildInn } from "./gasthaus-garkueche/inn.js";

const houseOf = (id) => HOUSES.find((house) => house.id === id);

/** The inn with the anchor and the cookshop beside it. */
export function build(canvas) {
    return [...buildInn(canvas, houseOf("gasthaus")), ...buildCookshop(canvas, houseOf("garkueche"))];
}
