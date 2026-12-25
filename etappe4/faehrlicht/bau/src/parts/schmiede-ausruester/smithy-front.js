import { ARCH, BEAM, EAVES, HALF, PARTITION, POST, STONE, STYLE } from "./smithy-plan.js";

const SPRING = 4;
const VOUSSOIR = "tuff_brick_stairs";
const PIERS = [PARTITION, PARTITION + 1, HALF - 1, HALF];
const SIGN_Z = 2;

export function buildSmithyFront(frame) {
    buildArch(frame);
    buildWindow(frame);
    hangHammer(frame);
    setOutside(frame);
}

/** Two piers with a round arch, wide enough to see the fire from the street. */
function buildArch(frame) {
    PIERS.forEach((x) => frame.fill([x, 1, 0], [x, SPRING, 0], STONE));
    for (const side of [-1, 1]) {
        const inner = side > 0 ? "east" : "west";
        frame.set(ARCH.x + side * 4, EAVES, 0, STONE);
        frame.set(ARCH.x + side * 3, EAVES, 0, `${VOUSSOIR}[facing=${inner},half=top]`);
        frame.set(ARCH.x + side * 2, EAVES + 1, 0, `${VOUSSOIR}[facing=${inner},half=top]`);
        frame.fill([ARCH.x + side * 2, EAVES, 0], [ARCH.x + side, EAVES, 0], "air");
        frame.set(ARCH.x + side, EAVES + 1, 0, "air");
        frame.set(ARCH.x + side, EAVES + 2, 0, STONE);
        const buttress = ARCH.x + side * 4;
        frame.fill([buttress, 1, 1], [buttress, 2, 1], STONE);
        frame.set(buttress, 3, 1, `${VOUSSOIR}[facing=north]`);
    }
    frame.fill([ARCH.x, EAVES, 0], [ARCH.x, EAVES + 1, 0], "air");
    frame.set(ARCH.x, EAVES + 2, 0, "chiseled_tuff_bricks");
    frame.set(ARCH.x, EAVES + 1, 0, "iron_chain");
    frame.set(ARCH.x, EAVES, 0, "lantern[hanging=true]");
}

function buildWindow(frame) {
    frame.fill([-6, 1, 0], [-4, 3, 0], (x, y) => (y === 1 ? STONE : "glass_pane"));
    for (const x of [-7, -3]) {
        for (const [y, half] of [[2, "bottom"], [3, "top"]]) {
            frame.set(x, y, 1, `${STYLE.wood}_trapdoor[facing=south,half=${half},open=true]`);
        }
    }
}

/** The mark of the house: a hammer hangs under the front gable. */
function hangHammer(frame) {
    frame.fill([1, EAVES + 2, SIGN_Z], [5, EAVES + 2, SIGN_Z], BEAM);
    frame.set(ARCH.x, EAVES + 3, SIGN_Z, POST);
    frame.fill([ARCH.x - 1, EAVES + 1, SIGN_Z], [ARCH.x + 1, EAVES + 1, SIGN_Z], "iron_block");
    frame.fill([ARCH.x, SPRING, SIGN_Z], [ARCH.x, EAVES, SIGN_Z], "waxed_exposed_lightning_rod[facing=down]");
}

function setOutside(frame) {
    frame.set(-1, 1, 2, "anvil[facing=south]");
    for (let x = -6; x <= -4; x++) {
        frame.set(x, 1, 1, "spruce_stairs[facing=north]");
    }
    frame.set(-8, 1, 1, "barrel[facing=up]");
    frame.set(-8, 2, 1, "potted_fern");
    frame.set(8, 1, 1, "barrel[facing=up]");
    frame.set(8, 2, 1, "lantern");
}
