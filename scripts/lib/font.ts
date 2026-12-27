import { inflateSync } from "node:zlib";

/** A WOFF file with its tables unpacked, because the renderer only reads TTF. */
export function ttf(woff: Buffer): Buffer {
  const count = woff.readUInt16BE(12);
  const directory = Buffer.alloc(12 + count * 16);
  const log = Math.floor(Math.log2(count));
  woff.copy(directory, 0, 4, 8);
  [count, 2 ** log * 16, log, count * 16 - 2 ** log * 16].forEach((value, i) => directory.writeUInt16BE(value, 4 + i * 2));
  const parts = [directory];
  let offset = directory.length;
  for (let i = 0; i < count; i++) {
    const entry = 44 + i * 20;
    const [start, packed, length, checksum] = [4, 8, 12, 16].map((at) => woff.readUInt32BE(entry + at)) as [number, number, number, number];
    const raw = woff.subarray(start, start + packed);
    const table = Buffer.alloc(Math.ceil(length / 4) * 4);
    (packed < length ? inflateSync(raw) : raw).copy(table);
    woff.copy(directory, 12 + i * 16, entry, entry + 4);
    [checksum, offset, length].forEach((value, k) => directory.writeUInt32BE(value, 16 + i * 16 + k * 4));
    parts.push(table);
    offset += table.length;
  }
  return Buffer.concat(parts);
}
