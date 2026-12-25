const PRIME_X = 374761393;
const PRIME_Z = 668265263;
const PRIME_MIX = 1274126177;
const UINT_RANGE = 4294967296;

/** Always the same number between 0 and 1 for the same place. */
export function chance(x, z, seed = 0) {
    let hash = Math.imul(x | 0, PRIME_X) ^ Math.imul(z | 0, PRIME_Z) ^ Math.imul(seed + 1, PRIME_MIX);
    hash = Math.imul(hash ^ (hash >>> 13), PRIME_MIX);
    return ((hash ^ (hash >>> 16)) >>> 0) / UINT_RANGE;
}

export function smoothstep(value, from, to) {
    const part = Math.min(1, Math.max(0, (value - from) / (to - from)));
    return part * part * (3 - 2 * part);
}

export function lerp(from, to, part) {
    return from + (to - from) * part;
}

/** Smooth hills between -1 and 1. */
export function hills(x, z, scale, seed = 0) {
    const cellX = Math.floor(x / scale);
    const cellZ = Math.floor(z / scale);
    const partX = smoothstep(x / scale - cellX, 0, 1);
    const partZ = smoothstep(z / scale - cellZ, 0, 1);
    const corner = (dx, dz) => chance(cellX + dx, cellZ + dz, seed);
    const north = lerp(corner(0, 0), corner(1, 0), partX);
    const south = lerp(corner(0, 1), corner(1, 1), partX);
    return lerp(north, south, partZ) * 2 - 1;
}
