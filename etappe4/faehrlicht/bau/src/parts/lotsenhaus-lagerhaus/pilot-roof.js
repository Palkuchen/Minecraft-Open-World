import { buildHullRoof } from "../../kit/hull-roof.js";
import { pick } from "../../kit/walls.js";
import { growToRoof, setRibs } from "../gasthaus-garkueche/roof-tools.js";
import { PILOT } from "./pilot-plan.js";

const { half, back, middle, eaves, roofLimit } = PILOT;
const HALF_WIDTH = 7;
const ENDS = 2;
const RIBS = [-6, -3, 0, 3, 6];
const SEED = 61;

export function buildPilotRoof(frame, style) {
    buildHullRoof(frame, { z: middle, y: eaves, halfLength: half, halfWidth: HALF_WIDTH, style, ends: ENDS, ribs: false });
    const ends = [];
    for (let z = back; z <= 0; z++) {
        ends.push([-half, z], [half, z]);
    }
    growToRoof(frame, ends, eaves + 1, roofLimit, (x, y, z) => (z === middle ? `${style.frame}[axis=y]` : pick(style.wall, z, y, SEED)));
    setRibs(frame, RIBS, { middle, halfWidth: HALF_WIDTH, from: eaves, limit: roofLimit, wood: style.frame });
}
