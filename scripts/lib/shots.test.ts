import { describe, expect, it } from "vitest";

import {
  assertSameSize,
  formatShots,
  mergeShots,
  parseShots,
  webpSize,
} from "./shots.ts";

function riff(chunk: string): Buffer {
  const bytes = Buffer.alloc(32);
  bytes.write("RIFF", 0, "ascii");
  bytes.write("WEBP", 8, "ascii");
  bytes.write(chunk, 12, "ascii");
  return bytes;
}

describe("shots.json", () => {
  it("changes only the entry it is given and keeps the list sorted", () => {
    const existing = {
      window: { width: 1280, height: 800 },
      menu: { width: 880, height: 512 },
      stats: { width: 824, height: 784 },
    };
    const next = mergeShots(existing, { stats: { width: 800, height: 700 } });

    expect(Object.keys(next)).toEqual(["menu", "stats", "window"]);
    expect(next.menu).toEqual(existing.menu);
    expect(next.window).toEqual(existing.window);
    expect(next.stats).toEqual({ width: 800, height: 700 });
  });

  it("writes pretty JSON with a trailing newline", () => {
    const text = formatShots({
      b: { width: 2, height: 3 },
      a: { width: 1, height: 1 },
    });
    expect(text).toBe(
      '{\n  "a": {\n    "width": 1,\n    "height": 1\n  },\n  "b": {\n    "width": 2,\n    "height": 3\n  }\n}\n',
    );
    expect(parseShots(text)).toEqual({
      a: { width: 1, height: 1 },
      b: { width: 2, height: 3 },
    });
  });

  it("refuses a bad entry", () => {
    expect(() => parseShots('{"a":{"width":0,"height":2}}')).toThrow("bad size for a");
  });
});

describe("picture sizes", () => {
  it("allows the same dark and light size", () => {
    expect(() =>
      assertSameSize("stats", { width: 824, height: 784 }, { width: 824, height: 784 }),
    ).not.toThrow();
  });

  it("fails when dark and light differ", () => {
    expect(() =>
      assertSameSize("stats", { width: 824, height: 784 }, { width: 820, height: 784 }),
    ).toThrow("stats: dark is 824x784, light is 820x784");
  });

  it("reads the size from each WebP header kind", () => {
    const extended = riff("VP8X");
    extended.writeUIntLE(2559, 24, 3);
    extended.writeUIntLE(1599, 27, 3);
    expect(webpSize(extended)).toEqual({ width: 2560, height: 1600 });

    const simple = riff("VP8 ");
    simple.writeUInt16LE(776, 26);
    simple.writeUInt16LE(135, 28);
    expect(webpSize(simple)).toEqual({ width: 776, height: 135 });

    const lossless = riff("VP8L");
    lossless[20] = 0x2f;
    lossless.writeUInt32LE((59 - 1) | ((19 - 1) << 14), 21);
    expect(webpSize(lossless)).toEqual({ width: 59, height: 19 });
  });

  it("refuses something that isn't a WebP", () => {
    expect(() => webpSize(Buffer.from("not a picture"))).toThrow("Not a WebP picture");
  });
});
