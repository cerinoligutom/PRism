export interface ShotSize {
  readonly width: number;
  readonly height: number;
}

export type ShotManifest = Readonly<Record<string, ShotSize>>;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isShotSize(value: unknown): value is ShotSize {
  return (
    isRecord(value) &&
    typeof value.width === "number" &&
    Number.isFinite(value.width) &&
    value.width > 0 &&
    typeof value.height === "number" &&
    Number.isFinite(value.height) &&
    value.height > 0
  );
}

/** The manifest has one entry per picture, sorted by name. */
export function sortedShots(shots: ShotManifest): Record<string, ShotSize> {
  const sorted: Record<string, ShotSize> = {};
  for (const name of Object.keys(shots).sort()) {
    const size = shots[name];
    if (size !== undefined) sorted[name] = { width: size.width, height: size.height };
  }
  return sorted;
}

/** Changes only the entries given, leaving the hand-taken pictures and the rest as they were. */
export function mergeShots(existing: ShotManifest, updates: ShotManifest): Record<string, ShotSize> {
  return sortedShots({ ...existing, ...updates });
}

export function formatShots(shots: ShotManifest): string {
  return `${JSON.stringify(sortedShots(shots), null, 2)}\n`;
}

export function parseShots(text: string): ShotManifest {
  const parsed: unknown = JSON.parse(text);
  if (!isRecord(parsed)) throw new Error("shots.json must contain an object");
  const shots: Record<string, ShotSize> = {};
  for (const [name, value] of Object.entries(parsed)) {
    if (!isShotSize(value)) {
      throw new Error(`shots.json has a bad size for ${name}`);
    }
    shots[name] = { width: value.width, height: value.height };
  }
  return shots;
}

export function sameSize(a: ShotSize, b: ShotSize): boolean {
  return a.width === b.width && a.height === b.height;
}

export function assertSameSize(
  name: string,
  dark: ShotSize,
  light: ShotSize,
): void {
  if (sameSize(dark, light)) return;
  throw new Error(
    `${name}: dark is ${dark.width}x${dark.height}, light is ${light.width}x${light.height}`,
  );
}

/** The stored WebP's pixel width and height, in device pixels. */
export function webpSize(bytes: Buffer): ShotSize {
  if (
    bytes.length < 30 ||
    bytes.toString("ascii", 0, 4) !== "RIFF" ||
    bytes.toString("ascii", 8, 12) !== "WEBP"
  ) {
    throw new Error("Not a WebP picture");
  }
  const chunk = bytes.toString("ascii", 12, 16);
  if (chunk === "VP8X") {
    return {
      width: 1 + bytes.readUIntLE(24, 3),
      height: 1 + bytes.readUIntLE(27, 3),
    };
  }
  if (chunk === "VP8 ") {
    return {
      width: bytes.readUInt16LE(26) & 0x3fff,
      height: bytes.readUInt16LE(28) & 0x3fff,
    };
  }
  if (chunk === "VP8L") {
    const packed = bytes.readUInt32LE(21);
    return {
      width: (packed & 0x3fff) + 1,
      height: ((packed >>> 14) & 0x3fff) + 1,
    };
  }
  throw new Error(`Unknown WebP chunk ${chunk}`);
}
