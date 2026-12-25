import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { deflateSync } from "node:zlib";
import { SEA_LEVEL } from "../../../entwurf/src/plan.js";
import { nbt, rootBytes } from "./nbt.js";

const REGIONS = "dimensions/minecraft/overworld/region";
/** Minecraft 26.4 */
const DATA_VERSION = 5136;
const CHUNK = 16;
const REGION = 32;
const SECTOR = 4096;
const ZLIB = 2;
const SECTIONS = { from: -4, to: 19 };
const MIN_BITS = 4;
const LONG_BITS = 64;
const SEABED = 50;

/** Writes the town as a world without light, the server works that out. Around the town there is open sea. */
export function writeWorld(world, folder) {
    const target = join(folder, REGIONS);
    mkdirSync(target, { recursive: true });
    const { west, east, north, south } = world.bounds;
    const region = (value) => Math.floor(value / (CHUNK * REGION));
    for (let z = region(north); z <= region(south); z++) {
        for (let x = region(west); x <= region(east); x++) {
            writeFileSync(join(target, `r.${x}.${z}.mca`), regionBytes(world, x, z));
        }
    }
}

function regionBytes(world, regionX, regionZ) {
    const offsets = Buffer.alloc(SECTOR);
    const body = [];
    let next = 2;
    for (let index = 0; index < REGION * REGION; index++) {
        const [x, z] = [regionX * REGION + (index % REGION), regionZ * REGION + Math.floor(index / REGION)];
        const packed = deflateSync(rootBytes(chunk(world, x, z)));
        const sectors = Math.ceil((packed.length + 5) / SECTOR);
        const bytes = Buffer.alloc(sectors * SECTOR);
        bytes.writeUInt32BE(packed.length + 1);
        bytes[4] = ZLIB;
        packed.copy(bytes, 5);
        body.push(bytes);
        offsets.writeUInt32BE(next * 256 + sectors, index * 4);
        next += sectors;
    }
    return Buffer.concat([offsets, Buffer.alloc(SECTOR), ...body]);
}

function chunk(world, x, z) {
    const sections = [];
    for (let y = SECTIONS.from; y <= SECTIONS.to; y++) {
        sections.push(nbt.compound({ Y: nbt.byte(y), block_states: blocks(world, x * CHUNK, y * CHUNK, z * CHUNK), biomes: nbt.compound({ palette: nbt.list([nbt.string("minecraft:meadow")]) }) }));
    }
    return nbt.compound({
        DataVersion: nbt.int(DATA_VERSION),
        xPos: nbt.int(x),
        yPos: nbt.int(SECTIONS.from),
        zPos: nbt.int(z),
        status: nbt.string("minecraft:full"),
        LastUpdate: nbt.long(0),
        InhabitedTime: nbt.long(0),
        sections: nbt.list(sections),
        block_entities: nbt.list([]),
    });
}

function textAt(world, x, y, z) {
    if (y === SECTIONS.from * CHUNK) {
        return "bedrock";
    }
    if (world.index(x, y, z) >= 0) {
        return world.at(x, y, z).text;
    }
    const { west, east, north, south, bottom } = world.bounds;
    const inside = x >= west && x <= east && z >= north && z <= south;
    if (inside) {
        return y < bottom ? "stone" : "air";
    }
    return y > SEA_LEVEL ? "air" : y > SEABED ? "water[level=0]" : "stone";
}

function blocks(world, x, y, z) {
    const palette = [];
    const known = new Map();
    const indices = new Uint16Array(CHUNK ** 3);
    for (let cell = 0; cell < indices.length; cell++) {
        const text = textAt(world, x + (cell % CHUNK), y + Math.floor(cell / CHUNK ** 2), z + (Math.floor(cell / CHUNK) % CHUNK));
        if (!known.has(text)) {
            known.set(text, palette.push(entry(text)) - 1);
        }
        indices[cell] = known.get(text);
    }
    const section = { palette: nbt.list(palette) };
    if (palette.length > 1) {
        section.data = nbt.longs(pack(indices, Math.max(MIN_BITS, Math.ceil(Math.log2(palette.length)))));
    }
    return nbt.compound(section);
}

/** A bare name sits in a compound with an empty key, a state with properties has `id` and `properties`. */
function entry(text) {
    const [name, list] = text.replace("]", "").split("[");
    if (!list) {
        return nbt.compound({ "": nbt.string(`minecraft:${name}`) });
    }
    const properties = Object.fromEntries(list.split(",").map((pair) => pair.split("=")).map(([key, value]) => [key, nbt.string(value)]));
    return nbt.compound({ id: nbt.string(`minecraft:${name}`), properties: nbt.compound(properties) });
}

/** Indices never cross the border between two longs. */
function pack(indices, bits) {
    const perLong = Math.floor(LONG_BITS / bits);
    const longs = [];
    for (let start = 0; start < indices.length; start += perLong) {
        let word = 0n;
        for (let place = Math.min(perLong, indices.length - start) - 1; place >= 0; place--) {
            word = (word << BigInt(bits)) | BigInt(indices[start + place]);
        }
        longs.push(word);
    }
    return longs;
}
