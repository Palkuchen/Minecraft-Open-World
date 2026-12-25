import { LIGHTHOUSE } from "../../../../entwurf/src/plan.js";
import { LANDS_OPEN, PANES, PANE_BASE, PANE_CLOSED, PANE_OPEN, PANE_ROWS } from "./panes.js";
import { band, disc, inward, rim } from "./shape.js";

const COPPER = "waxed_oxidized_cut_copper";
const DECK = LIGHTHOUSE.height;
const DECK_RADIUS = 7.6;
const NECK_RADIUS = 5.4;
const POSTS = [[3, 3], [3, -3], [-3, 3], [-3, -3]];
const RING = 4;
const EAVES = PANE_BASE + PANE_ROWS;
const DOME = [5.6, 4.6, 3.7, 2.3];
const MAST = 3;
const LAMP = { bottom: PANE_BASE, top: PANE_BASE + PANE_ROWS - 2 };

export function buildLantern(frame) {
    buildGallery(frame);
    buildGlassRoom(frame);
    buildLamp(frame);
    buildDome(frame);
    return [
        { name: "lantern room", at: [2, DECK + 1, 0] },
        { name: "gallery east", at: [6, DECK + 1, 0] },
        { name: "gallery west", at: [-6, DECK + 1, 0] },
    ];
}

/** The deck rests on two rows of corbels and on longer struts below its rail posts. */
function buildGallery(frame) {
    disc(DECK_RADIUS).forEach(([x, z]) => frame.set(x, DECK, z, "spruce_planks"));
    band(NECK_RADIUS + 1, DECK_RADIUS).forEach(([x, z]) => frame.set(x, DECK, z, COPPER));
    band(NECK_RADIUS, NECK_RADIUS + 1.2).forEach(([x, z]) => frame.set(x, DECK - 1, z, `${COPPER}_stairs[facing=${inward(x, z)},half=top]`));
    for (const [x, z] of band(NECK_RADIUS, NECK_RADIUS + 1)) {
        if (Math.min(Math.abs(x), Math.abs(z)) === 2) {
            frame.set(x, DECK - 1, z, COPPER);
            frame.set(x, DECK - 2, z, `${COPPER}_stairs[facing=${inward(x, z)},half=top]`);
        }
    }
    rim(DECK_RADIUS).forEach(([x, z]) => frame.set(x, DECK + 1, z, "waxed_oxidized_copper_bars"));
}

function buildGlassRoom(frame) {
    for (let along = -2; along <= 2; along++) {
        for (const [x, z] of [[RING, along], [-RING, along], [along, RING], [along, -RING]]) {
            frame.set(x, DECK, z, COPPER);
            frame.fill([x, DECK + 1, z], [x, PANE_BASE - 1, z], Math.abs(along) === 1 ? "waxed_oxidized_chiseled_copper" : "waxed_oxidized_copper");
        }
    }
    POSTS.forEach(([x, z]) => frame.fill([x, DECK + 1, z], [x, EAVES - 1, z], COPPER));
    frame.set(-RING, DECK + 1, 0, "waxed_oxidized_copper_door[facing=east,half=lower]");
    frame.set(-RING, DECK + 2, 0, "waxed_oxidized_copper_door[facing=east,half=upper]");
    const { canvas } = frame;
    PANES.forEach((place, land) => canvas.set(...place, land < LANDS_OPEN ? PANE_OPEN : PANE_CLOSED));
}

/** A big warm core on a copper base under a copper cap. */
function buildLamp(frame) {
    frame.fill([-1, DECK + 1, -1], [1, DECK + 1, 1], COPPER);
    frame.fill([-1, DECK + 2, -1], [1, DECK + 2, 1], "waxed_oxidized_chiseled_copper");
    frame.fill([-1, LAMP.bottom, -1], [1, LAMP.top, 1], "ochre_froglight");
    for (const [x, z] of band(0, 1.5)) {
        frame.set(x, LAMP.top + 1, z, `${COPPER}_stairs[facing=${inward(x, z)}]`);
    }
    frame.set(0, LAMP.top + 1, 0, COPPER);
}

/** Every course ends in stairs that climb to the mast. */
function buildDome(frame) {
    DOME.forEach((radius, course) => {
        const y = EAVES + course;
        const above = DOME[course + 1] ?? 1;
        disc(radius).forEach(([x, z]) => frame.set(x, y, z, COPPER));
        band(above, radius).forEach(([x, z]) => frame.set(x, y, z, `${COPPER}_stairs[facing=${inward(x, z)}]`));
        band(above - 1, above).forEach(([x, z]) => frame.set(x, y, z, COPPER));
    });
    const top = EAVES + DOME.length;
    frame.set(0, top, 0, "waxed_oxidized_chiseled_copper");
    frame.fill([0, top + 1, 0], [0, top + MAST, 0], "waxed_oxidized_lightning_rod");
}
