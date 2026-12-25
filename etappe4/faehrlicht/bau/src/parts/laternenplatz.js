import { buildLandGate } from "./laternenplatz/gate.js";
import { buildFountain } from "./laternenplatz/fountain.js";
import { buildNoticeBoard } from "./laternenplatz/notice-board.js";
import { layPaving } from "./laternenplatz/paving.js";
import { buildBench, buildLampMast } from "./laternenplatz/street-furniture.js";
import { buildTreeIsland } from "./laternenplatz/tree-island.js";
import { buildVault } from "./laternenplatz/vault.js";
import { CENTER, GROUND } from "./laternenplatz/site.js";

const MASTS = [[-121, 9], [-137, 19], [-130, 19]];
const BENCHES = [{ x: -122, z: 0, facing: "west", sides: [-7, 7] }, { x: -133, z: 0, facing: "north", sides: [19] }, { x: -133, z: 0, facing: "south", sides: [-19] }];

/** Returns the places a player must be able to walk to. */
export function build(canvas) {
    layPaving(canvas);
    const gatePlaces = buildLandGate(canvas);
    const vaultPlaces = buildVault(canvas);
    buildFountain(canvas, { x: -133, z: 10 });
    buildNoticeBoard(canvas, { x: -140, z: -15 });
    for (const side of [-1, 1]) {
        buildTreeIsland(canvas, { x: -124, z: 15 * side, side });
        MASTS.forEach(([x, z]) => buildLampMast(canvas, x, z * side));
    }
    BENCHES.forEach(({ x, facing, sides }) => sides.forEach((z) => buildBench(canvas, [x, GROUND, z], facing)));
    return [
        { name: "square, middle", at: [CENTER.x, GROUND + 1, CENTER.z] },
        { name: "fountain", at: [-130, GROUND + 1, 9] },
        { name: "notice board", at: [-138, GROUND + 1, -15] },
        ...gatePlaces,
        ...vaultPlaces,
    ];
}
