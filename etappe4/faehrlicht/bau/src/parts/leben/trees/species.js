import { dice } from "../random.js";
import { along, growCloud, growLimb, growRoots, mixLeaves } from "./growth.js";

const TURN = Math.PI * 2;
const WEST = Math.PI;
const SEED = 610;

/** Bent to the west by the sea wind, with flat pads of needles and a long bare trunk. */
export function growPine(draft, { x, ground, z, size }) {
    const { next, between } = dice(x, z, SEED);
    const wood = "spruce_wood";
    const height = [7, 10, 14][size] + Math.floor(next() * 3);
    const lean = height * between(0.32, 0.5);
    const sway = between(-1.5, 1.5);
    const trunk = [0, 0.3, 0.55, 0.78, 1].map((part) => [x - lean * part ** 1.7, ground + 1 + (height - 1) * part, z + sway * part]);
    const thick = [0.6, 1, 1.2][size];
    const leaf = mixLeaves(["spruce_leaves", "azalea_leaves", "spruce_leaves"], SEED + 1, { second: 0.12, accent: 0 });
    const pad = (at, wide, high) => growCloud(draft, [Math.round(at[0]) - 1, at[1], at[2]], { wide: wide * 1.3, deep: wide, high, leaf, seed: SEED + 2 });
    const top = growLimb(draft, wood, trunk, [thick, 0.4]);
    pad(top, 2.2 + size * 0.55, 1.25);
    for (let branch = 0; branch < 2 + size * 2; branch++) {
        const part = 0.5 + (0.42 * (branch + next() * 0.6)) / (2 + size * 2);
        const from = [x - lean * part ** 1.7, ground + 1 + (height - 1) * part, z + sway * part];
        const side = branch % 2 === 0 ? 1 : -1;
        const tip = growLimb(draft, wood, [from, along(from, WEST + side * between(0.5, 1.5), between(2, 3) + size * 0.7, between(0.6, 1.8))], [0.4, 0.4]);
        pad(tip, between(1.5, 2) + size * 0.35, 1.05);
    }
    growRoots(draft, { x, ground, z }, { wood, stairs: "spruce_stairs", thick, seed: SEED + 3 });
}

/** Slim and pale, with small airy clouds of gold up the whole upper half. */
export function growBirch(draft, { x, ground, z, size }) {
    const { next, between } = dice(x, z, SEED + 10);
    const wood = "birch_wood";
    const height = [8, 10, 13][size] + Math.floor(next() * 3);
    const [leanX, leanZ] = [between(-1.6, 0.6), between(-1.2, 1.2)];
    const at = (part) => [x + leanX * part ** 2, ground + 1 + (height - 1) * part, z + leanZ * part ** 2];
    const leaf = mixLeaves(["yellow_poplar_leaves", "birch_leaves"], SEED + 11, { second: 0.16 });
    const top = growLimb(draft, wood, [at(0), at(0.5), at(1)], [size === 2 ? 0.9 : 0.4, 0.4]);
    growCloud(draft, [top[0], top[1] + 1, top[2]], { wide: 1.5 + size * 0.2, high: 1.9, leaf, seed: SEED + 12 });
    const start = next() * TURN;
    const branches = 4 + size * 2;
    for (let branch = 0; branch < branches; branch++) {
        const part = 0.45 + (0.45 * branch) / branches;
        const from = at(part);
        const tip = growLimb(draft, wood, [from, along(from, start + branch * 2.4, between(1.5, 2.6) + (1 - part) * size, between(0.8, 1.8))], [0.4, 0.4]);
        growCloud(draft, tip, { wide: between(1.4, 1.9) + (1 - part), high: between(1.1, 1.4), leaf, seed: SEED + 13 });
    }
    growRoots(draft, { x, ground, z }, { wood, thick: size === 2 ? 1 : 0, seed: SEED + 14 });
}

const AUTUMN = [["orange_poplar_leaves", "yellow_poplar_leaves"], ["yellow_poplar_leaves", "orange_poplar_leaves"], ["orange_poplar_leaves", "yellow_poplar_leaves", "oak_leaves"]];

/** Forks low and carries a wide, layered crown in orange and gold. */
export function growAutumn(draft, spot) {
    const roll = dice(spot.x, spot.z, SEED + 20);
    growBroad(draft, spot, roll, {
        wood: "poplar_wood",
        stairs: "poplar_stairs",
        height: [7, 9, 12][spot.size],
        fork: 0.38,
        spread: [2.4, 3.2, 4.2][spot.size],
        limbs: [3, 5, 7][spot.size],
        cloud: { wide: [1.9, 2.2, 2.6][spot.size], high: 1.4 },
        thick: [0.4, 0.9, 1.2][spot.size],
        leaf: mixLeaves(roll.pick(AUTUMN), SEED + 21, { second: 0.24, accent: 0.04 }),
        seed: SEED + 22,
    });
}

/** A broad green tree with a heavy trunk. */
export function growRound(draft, spot) {
    const roll = dice(spot.x, spot.z, SEED + 30);
    growBroad(draft, spot, roll, {
        wood: "oak_wood",
        stairs: "oak_stairs",
        height: [7, 10, 13][spot.size],
        fork: 0.45,
        spread: [2.2, 3.4, 4.8][spot.size],
        limbs: [4, 6, 8][spot.size],
        cloud: { wide: [2.1, 2.6, 3.1][spot.size], high: 1.8 },
        thick: [0.6, 1, 1.2][spot.size],
        leaf: mixLeaves(["oak_leaves", "dark_oak_leaves", "azalea_leaves"], SEED + 31, { second: 0.26, accent: 0.1 }),
        seed: SEED + 32,
    });
}

/** Low and crooked, for gardens. */
export function growFruit(draft, spot) {
    const roll = dice(spot.x, spot.z, SEED + 40);
    growBroad(draft, spot, roll, {
        wood: "dark_oak_wood",
        stairs: "dark_oak_stairs",
        height: [4, 5, 6][spot.size],
        fork: 0.45,
        spread: [1.6, 2, 2.6][spot.size],
        limbs: [2, 3, 4][spot.size],
        cloud: { wide: [1.7, 1.9, 2.1][spot.size], high: 1.35 },
        thick: 0.4,
        leaf: mixLeaves(["azalea_leaves", "oak_leaves", "flowering_azalea_leaves"], SEED + 41, { second: 0.4, accent: 0.2 }),
        seed: SEED + 42,
    });
}

function growBroad(draft, { x, ground, z }, { next, between }, { wood, stairs, height, fork, spread, limbs, cloud, thick, leaf, seed }) {
    const tall = height + Math.floor(next() * 2);
    const [leanX, leanZ] = [between(-1.8, 0.4), between(-1, 1)];
    const at = (part) => [x + leanX * part, ground + 1 + (tall - 1) * part, z + leanZ * part * part];
    const top = growLimb(draft, wood, [at(0), at(fork), at(0.86)], [thick, 0.4]);
    growCloud(draft, [top[0], top[1] + 1, top[2]], { ...cloud, high: cloud.high + 0.3, leaf, seed });
    const start = next() * TURN;
    for (let limb = 0; limb < limbs; limb++) {
        const part = fork + ((0.42 * limb) / limbs) * between(0.8, 1.1);
        const from = at(part);
        const reach = spread * (1.1 - part * 0.5) * between(0.85, 1.15);
        const angle = start + limb * 2.4;
        const middle = along(from, angle, reach * 0.5, tall * 0.08 + 0.3);
        const tip = growLimb(draft, wood, [from, middle, along(middle, angle + between(-0.4, 0.4), reach * 0.55, tall * 0.13 + 0.4)], [0.4, 0.4]);
        growCloud(draft, [tip[0], tip[1] + (limb % 2), tip[2]], { wide: cloud.wide * between(0.8, 1.08), deep: cloud.wide * between(0.8, 1.08), high: cloud.high * between(0.85, 1.05), leaf, seed: seed + 1 });
    }
    growRoots(draft, { x, ground, z }, { wood, stairs, thick, seed: seed + 2 });
}

const SHRUBS = [["oak_leaves", "azalea_leaves", "flowering_azalea_leaves"], ["azalea_leaves", "flowering_azalea_leaves"], ["spruce_leaves", "azalea_leaves"], ["orange_poplar_leaves", "yellow_poplar_leaves"]];

/** Two or three low mounds around a short stem. */
export function growShrub(draft, { x, ground, z, size, kind }) {
    const { between, next } = dice(x, z, SEED + 50);
    const leaf = mixLeaves(SHRUBS[kind ?? Math.floor(next() * 3)], SEED + 51, { second: 0.25, accent: 0.1 });
    draft.set(x, ground + 1, z, "oak_wood[axis=y]");
    growCloud(draft, [x, ground + 1, z], { wide: 1.2 + size * 0.5, high: 1.2 + size * 0.5, leaf, seed: SEED + 52 });
    for (let mound = 0; mound < size; mound++) {
        const at = along([x, ground + 1, z], next() * TURN, 1.4 + size * 0.3, 0).map(Math.round);
        growCloud(draft, at, { wide: between(1.1, 1.7), high: between(1, 1.4), leaf, seed: SEED + 53 });
    }
}

/** What the wind has left: a bleached trunk with a few bare arms. */
export function growDead(draft, { x, ground, z, size }) {
    const { next, between } = dice(x, z, SEED + 60);
    const wood = "stripped_pale_oak_wood";
    const height = 4 + size * 2;
    const lean = between(1.5, 3);
    const at = (part) => [x - lean * part ** 1.5, ground + 1 + height * part, z + part];
    growLimb(draft, wood, [at(0), at(0.5), at(1)], [size > 1 ? 1 : 0.4, 0.4]);
    for (let arm = 0; arm < 2 + size; arm++) {
        const from = at(0.45 + (0.45 * arm) / (2 + size));
        growLimb(draft, wood, [from, along(from, WEST + between(-1.4, 1.4) + (arm % 2) * next(), between(1.6, 3), between(0.4, 2))], [0.4, 0.4]);
    }
    growRoots(draft, { x, ground, z }, { wood, stairs: "pale_oak_stairs", thick: size > 1 ? 1 : 0, share: 0.5, seed: SEED + 61 });
}
