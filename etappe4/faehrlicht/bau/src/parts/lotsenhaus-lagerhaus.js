import { HOUSES } from "../../../entwurf/src/plan.js";
import { buildPilotHouse } from "./lotsenhaus-lagerhaus/pilot.js";
import { buildWarehouse } from "./lotsenhaus-lagerhaus/store.js";

const houseOf = (id) => HOUSES.find((house) => house.id === id);

/** The pilot house with its lookout north of the square and the warehouse with its hoist south of it. */
export function build(canvas) {
    return [...buildPilotHouse(canvas, houseOf("lotsenhaus")), ...buildWarehouse(canvas, houseOf("lagerhaus"))];
}
