import { LEVELS } from "../../../../../entwurf/src/plan.js";
import { isStreet, levelAt } from "../../../../../entwurf/src/relief.js";

/** Lines across the street: at a fixed z from west to east, or at a fixed x from north to south. */
const LINES = [
    { level: 1, z: -40, from: -83 }, { level: 1, z: 40, from: -82 },
    { level: 1, z: -16, from: -90 }, { level: 1, z: 30, from: -87 },
    { level: 2, z: -44, from: -115 }, { level: 2, z: 47, from: -114 },
    { level: 2, z: -30, from: -119 }, { level: 2, z: 33, from: -118 },
    { level: 3, z: -36, from: -152 }, { level: 3, z: 40, from: -151 },
    { level: 3, z: -52, from: -147 }, { level: 3, z: 57, from: -145 },
    { level: 1, x: -76, from: 57 }, { level: 1, x: -92, from: 57 },
    { level: 1, x: -72, from: -72 },
    { level: 2, x: -116, from: -61 }, { level: 2, x: -92, from: 104 }, { level: 2, x: -84, from: 104 },
];
const TOP = 7;
const DROPS = [1, 2, 1];
const EVERY = 2;
const LONGEST = 13;

/** Chains with lanterns between two masts. The lowest light hangs five blocks above the road. */
export function hangGarlands(site, lights) {
    LINES.forEach((line) => hang(site, lights, line));
}

function hang(site, lights, { level, x, z, from }) {
    const alongX = z !== undefined;
    const { ground } = LEVELS[level];
    const cell = (step) => (alongX ? [step, z] : [x, step]);
    const isWay = (step) => isStreet(...cell(step)) && levelAt(...cell(step)) === level;
    if (!isWay(from)) {
        return false;
    }
    let [first, last] = [from, from];
    while (isWay(first - 1) && last - first <= LONGEST) {
        first--;
    }
    while (isWay(last + 1) && last - first <= LONGEST) {
        last++;
    }
    const isFree = (step) => site.isOpen(...cell(step)) && site.ground(...cell(step)) === ground;
    const start = [first - 1, first - 2, first].find(isFree);
    const end = [last + 1, last + 2, last].find(isFree);
    if (start === undefined || end === undefined || end - start > LONGEST + 2) {
        return false;
    }
    const draft = site.draft();
    const put = (step, up, state) => draft.set(cell(step)[0], ground + up, cell(step)[1], state);
    for (const post of [start, end]) {
        put(post, 1, "polished_tuff_wall");
        for (let up = 2; up <= TOP; up++) {
            put(post, up, "dark_oak_fence");
        }
        put(post, TOP + 1, "dark_oak_slab");
    }
    const hung = [];
    for (let step = start + 1; step < end; step++) {
        put(step, TOP, `iron_chain[axis=${alongX ? "x" : "z"}]`);
        const number = (step - start) / EVERY;
        if (Number.isInteger(number) && end - step >= EVERY) {
            const drop = DROPS[number % DROPS.length];
            for (let link = 1; link < drop; link++) {
                put(step, TOP - link, "iron_chain[axis=y]");
            }
            put(step, TOP - drop, "lantern[hanging=true]");
            hung.push([cell(step)[0], ground + TOP - drop, cell(step)[1]]);
        }
    }
    const built = site.build(draft);
    if (built) {
        hung.forEach((light) => lights.add(...light));
    }
    return built;
}
