import { inlandAt } from "../../../../../entwurf/src/coast.js";
import { chance, hills } from "../../../../../entwurf/src/noise.js";
import { BOUNDS, LEVELS, NECK, SEA_LEVEL, toPolar } from "../../../../../entwurf/src/plan.js";
import { growAutumn, growBirch, growDead, growFruit, growPine, growRound, growShrub } from "./species.js";

const SEED = 660;
const GROW = { pine: growPine, birch: growBirch, autumn: growAutumn, round: growRound, fruit: growFruit, shrub: growShrub, dead: growDead };
/** Room that a tree of each size takes from its neighbours. */
const ROOM = { pine: [3.4, 4.4, 5.4], birch: [2.8, 3.2, 3.8], autumn: [3.8, 4.8, 6.2], round: [3.8, 5.2, 7], fruit: [3.6, 4, 4.6], shrub: [1.8, 2.4, 3], dead: [4, 5, 6] };
const PASSES = [
    { tries: 5000, size: 2, share: 0.5 },
    { tries: 12000, size: 1, share: 0.8 },
    { tries: 14000, size: 0, share: 0.7 },
    { tries: 9000, size: 1, share: 1.6, town: true },
    { tries: 9000, size: 0, share: 1.6, town: true },
    { tries: 12000, size: 1, share: 0.4, shrub: true },
    { tries: 14000, size: 0, share: 0.6, shrub: true },
];
const TOWN_GAP = 7;
const COAST = 15;
const COAST_DENSITY = 0.4;
const SLOPE = 2;
const PINE_SLOPE = 4;
const SHRUB_SLOPE = 2;
const CROWN_OVER_STREET = 5;
const SEAM = NECK.seam;
const BOW_VIEW = { x: -96, z: -123, y: 88, halfAngle: 0.24, toX: -7, toZ: 0, toY: 66 };

/** Grows single trees in town and small woods with clearings around it. */
export class Woods {
    constructor(site) {
        this.site = site;
        this.trunks = new Map();
        this.shade = new Map();
    }

    plantAll() {
        PASSES.forEach((pass, index) => {
            for (let step = 0; step < pass.tries; step++) {
                const x = BOUNDS.west + 4 + Math.floor(chance(step, index, SEED) * (BOUNDS.east - BOUNDS.west - 8));
                const z = BOUNDS.north + 4 + Math.floor(chance(step, index, SEED + 1) * (BOUNDS.south - BOUNDS.north - 8));
                this.consider(x, z, pass);
            }
        });
    }

    consider(x, z, { size, share, shrub, town }) {
        if (town && this.site.level(x, z) < 1) {
            return;
        }
        const kind = shrub ? "shrub" : this.kindAt(x, z);
        if (!kind || this.site.ground(x, z) < SEA_LEVEL + 2 || chance(x, z, SEED + 2) > share * this.densityAt(x, z, shrub)) {
            return;
        }
        const inTown = this.site.level(x, z) >= 0;
        const isTight = inTown && size === 2;
        this.plant(kind, x, z, isTight ? 1 : size, { gap: inTown && !shrub ? TOWN_GAP : 0 });
    }

    densityAt(x, z, shrub) {
        const { site } = this;
        if (site.isOnHill(x, z)) {
            return shrub ? 0.05 : 0;
        }
        if (site.level(x, z) >= 0) {
            return shrub ? 0.35 : 0.6;
        }
        if (x < SEAM) {
            return shrub ? 0.1 : 0.07;
        }
        const wood = hills(x, z, 44, SEED + 3) + 0.45 * hills(x, z, 17, SEED + 4);
        const wild = Math.max(0, Math.min(1, (wood + 0.32) * 1.7));
        const clearing = hills(x, z, 21, SEED + 5) > 0.52 ? 0.05 : 1;
        const onNeck = x < -205 ? 0.35 : 1;
        const isCoast = inlandAt(x, z) < COAST;
        return (isCoast ? COAST_DENSITY : wild * clearing) * onNeck;
    }

    kindAt(x, z) {
        const luck = chance(x, z, SEED + 6);
        const { radius } = toPolar(x, z);
        if (this.site.level(x, z) >= 0) {
            return luck < 0.34 ? "birch" : luck < 0.74 ? "autumn" : luck < 0.9 ? "fruit" : "round";
        }
        const inland = inlandAt(x, z);
        if (inland < 5) {
            return luck < 0.12 ? "dead" : null;
        }
        if (inland < COAST || x < -205) {
            return luck < 0.96 ? "pine" : "dead";
        }
        const patch = hills(x, z, 34, SEED + 7) + (luck - 0.5) * 0.5;
        const nearTown = radius < LEVELS[3].outer + 14;
        if (patch > 0.3) {
            return "birch";
        }
        if (patch < -0.3) {
            return "pine";
        }
        return patch < (nearTown ? -0.12 : 0.05) ? "round" : "autumn";
    }

    /** Returns true when the tree stood and has been built. */
    plant(kind, x, z, size, { gap = 0, force = false } = {}) {
        const { site } = this;
        const room = ROOM[kind][size];
        const isShrub = kind === "shrub";
        if (!force && (!this.hasFooting(x, z, isShrub ? 1 : 2, isShrub ? SHRUB_SLOPE : kind === "pine" && size < 2 ? PINE_SLOPE : SLOPE) || !this.hasDistance(x, z, room, gap, isShrub))) {
            return false;
        }
        const draft = site.draft();
        GROW[kind](draft, { x, ground: site.ground(x, z), z, size });
        draft.prune();
        const built = site.build(draft, { lost: isShrub ? 0.45 : 0.08, isWelcome: (...cell) => this.isWelcome(...cell) });
        if (!built) {
            return false;
        }
        this.remember(kind, x, z, room);
        return true;
    }

    remember(kind, x, z, room) {
        const key = `${Math.floor(x / 16)},${Math.floor(z / 16)}`;
        this.trunks.set(key, [...(this.trunks.get(key) ?? []), { kind, x, z, room }]);
        const reach = Math.ceil(room);
        for (let dx = -reach; dx <= reach; dx++) {
            for (let dz = -reach; dz <= reach; dz++) {
                if (Math.hypot(dx, dz) <= room) {
                    this.shade.set(`${x + dx},${z + dz}`, kind);
                }
            }
        }
    }

    hasFooting(x, z, reach, drop) {
        const { site } = this;
        const ground = site.ground(x, z);
        for (let dx = -reach; dx <= reach; dx++) {
            for (let dz = -reach; dz <= reach; dz++) {
                const isGood = site.isOpen(x + dx, z + dz) && site.isSoil(x + dx, z + dz) && !site.isRoad(x + dx, z + dz, 1) && Math.abs(site.ground(x + dx, z + dz) - ground) <= drop;
                if (!isGood || site.isSecret(x + dx, z + dz, 2)) {
                    return false;
                }
            }
        }
        return !site.isOnAxis(x, z, 2);
    }

    hasDistance(x, z, room, gap, isShrub) {
        const [tileX, tileZ] = [Math.floor(x / 16), Math.floor(z / 16)];
        for (let dx = -1; dx <= 1; dx++) {
            for (let dz = -1; dz <= 1; dz++) {
                for (const other of this.trunks.get(`${tileX + dx},${tileZ + dz}`) ?? []) {
                    const overlap = isShrub || other.kind === "shrub" ? 0.6 : 0.8;
                    if (Math.hypot(other.x - x, other.z - z) < Math.max((room + other.room) * overlap, other.kind === "shrub" ? 0 : gap)) {
                        return false;
                    }
                }
            }
        }
        return true;
    }

    /** Crowns stay out of the views and high above the streets. */
    isWelcome(x, y, z) {
        const { site } = this;
        if (site.isOnAxis(x, z) || blocksBowspritView(x, y, z)) {
            return false;
        }
        return !(site.isRoad(x, z) || site.paths.has(`${x},${z}`)) || y > site.ground(x, z) + CROWN_OVER_STREET;
    }
}

function blocksBowspritView(x, y, z) {
    const [dx, dz] = [x - BOW_VIEW.x, z - BOW_VIEW.z];
    const distance = Math.hypot(dx, dz);
    const [aimX, aimZ] = [BOW_VIEW.toX - BOW_VIEW.x, BOW_VIEW.toZ - BOW_VIEW.z];
    const reach = Math.hypot(aimX, aimZ);
    const aside = Math.acos((dx * aimX + dz * aimZ) / (Math.max(distance, 1) * reach));
    return distance < reach && aside < BOW_VIEW.halfAngle && y > BOW_VIEW.y + ((BOW_VIEW.toY - BOW_VIEW.y) * distance) / reach - 2;
}
