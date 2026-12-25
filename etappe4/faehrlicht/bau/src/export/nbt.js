const TAG = { byte: 1, int: 3, long: 4, string: 8, list: 9, compound: 10, longs: 12 };

const name = (text) => {
    const bytes = Buffer.from(text, "utf8");
    const size = Buffer.alloc(2);
    size.writeUInt16BE(bytes.length);
    return Buffer.concat([size, bytes]);
};

const int = (value) => {
    const bytes = Buffer.alloc(4);
    bytes.writeInt32BE(value);
    return bytes;
};

/** Values with their type, ready to be written. */
export const nbt = {
    byte: (value) => ({ tag: TAG.byte, bytes: Buffer.from([value & 255]) }),
    int: (value) => ({ tag: TAG.int, bytes: int(value) }),
    long: (value) => {
        const bytes = Buffer.alloc(8);
        bytes.writeBigInt64BE(BigInt(value));
        return { tag: TAG.long, bytes };
    },
    string: (value) => ({ tag: TAG.string, bytes: name(value) }),
    longs: (values) => {
        const bytes = Buffer.alloc(4 + values.length * 8);
        bytes.writeInt32BE(values.length);
        values.forEach((value, index) => bytes.writeBigUInt64BE(value, 4 + index * 8));
        return { tag: TAG.longs, bytes };
    },
    list: (values) => ({ tag: TAG.list, bytes: Buffer.concat([Buffer.from([values[0]?.tag ?? 0]), int(values.length), ...values.map(({ bytes }) => bytes)]) }),
    compound: (entries) => ({ tag: TAG.compound, bytes: Buffer.concat([...Object.entries(entries).flatMap(([key, { tag, bytes }]) => [Buffer.from([tag]), name(key), bytes]), Buffer.from([0])]) }),
};

export function rootBytes(value) {
    return Buffer.concat([Buffer.from([value.tag]), name(""), value.bytes]);
}
