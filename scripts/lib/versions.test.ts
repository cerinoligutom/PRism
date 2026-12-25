import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

import { isVersion, PLACES, readPlace, writePlace } from "./versions.ts";

const text = (file: string): string => readFileSync(resolve(file), "utf8");
const names = PLACES.map((place) => place.name);

/** What every place holds after setting this version in the repository's own files. */
function valuesAt(version: string): Record<string, string> {
  return Object.fromEntries(
    PLACES.map((place) => [
      place.name,
      readPlace(writePlace(text(place.file), place, version), place),
    ]),
  );
}

describe("versions", () => {
  it.each(["2.0.0", "2.0.0-alpha.1", "10.20.30-rc.12"])("takes %s", (version) => {
    expect(isVersion(version)).toBe(true);
  });

  it.each(["", "v2.0.0", "2.0", "2.0.0-alpha", "2.0.0-1", "2.0.0-alpha.1.2", "2.0.0+1", "2.0.0 "])(
    "refuses '%s'",
    (version) => {
      expect(isVersion(version)).toBe(false);
    },
  );

  it("writes a release into every place", () => {
    expect(valuesAt("3.4.5")).toEqual({
      ...Object.fromEntries(names.map((name) => [name, "3.4.5"])),
      "tauri.conf.json, updates": "latest.json",
    });
  });

  it("gives a pre-release a number for Windows and a list of its own", () => {
    expect(valuesAt("3.4.5-alpha.6")).toEqual({
      ...Object.fromEntries(names.map((name) => [name, "3.4.5-alpha.6"])),
      "tauri.conf.json, .msi": "3.4.5.6",
      "tauri.conf.json, updates": "prerelease.json",
    });
  });

  it.each(PLACES)("changes nothing else in $file for $name", (place) => {
    const before = text(place.file);
    const there = writePlace(before, place, "3.4.5-alpha.6");
    const line = (all: string): string[] => all.split("\n");
    const changed = line(there).filter((each, index) => each !== line(before)[index]);
    expect(changed).toHaveLength(1);
  });

  it("says which place is missing", () => {
    const [place] = PLACES;
    expect(() => writePlace("{}", place!, "3.4.5")).toThrow("package.json: no version found");
  });
});
