import { Grid } from "./grid.js";
import { buildHarbour } from "./harbour.js";
import { buildHouse, layOutHomes } from "./houses.js";
import { buildLighthouse } from "./lighthouse.js";
import { plant } from "./nature.js";
import { buildPlaces } from "./places.js";
import { BOUNDS, HOUSES } from "./plan.js";
import { layDoorPaths } from "./streets.js";
import { buildTerrain } from "./terrain.js";

export function buildTown() {
    const grid = new Grid(BOUNDS);
    const homes = layOutHomes();
    const houses = [...HOUSES, ...homes];
    buildTerrain(grid);
    houses.forEach((house) => buildHouse(grid, house));
    buildHarbour(grid);
    buildPlaces(grid);
    buildLighthouse(grid);
    layDoorPaths(grid, houses);
    plant(grid, houses);
    return { grid, homes };
}
