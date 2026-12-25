// Writes PRism's version into every file that holds it, or checks that they
// agree. Each toolchain reads its own file, and CI and orca.yaml use the lock
// file as it is. scripts/lib/versions.ts lists the places.
//
// Usage:
//   pnpm bump-version 2.1.0           -> a release
//   pnpm bump-version 2.1.0-alpha.1   -> a pre-release, to try it first
//   pnpm check-version                -> CI guard; non-zero exit on drift
//
// Run directly by Node, which strips the types (see the pnpm scripts).

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { isVersion, PLACES, readPlace, writePlace } from "./lib/versions.ts";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const FILES = [...new Set(PLACES.map((place) => place.file))];

const texts = new Map(FILES.map((file) => [file, readFileSync(resolve(ROOT, file), "utf8")]));

const textOf = (file: string): string => texts.get(file) ?? "";

function check(): void {
  const found = PLACES.map((place) => ({ ...place, there: readPlace(textOf(place.file), place) }));
  const version = found[0]?.there ?? "";
  const wrong = found.filter((place) => place.there !== place.value(version));
  if (wrong.length === 0) {
    console.log(`bump-version: every file is at ${version}`);
    return;
  }
  console.error(`bump-version: package.json is at ${version}, but`);
  for (const place of wrong) {
    console.error(`  ${place.name} has ${place.there} instead of ${place.value(version)}`);
  }
  process.exitCode = 1;
}

function set(version: string): void {
  const changed = FILES.filter((file) => {
    const before = textOf(file);
    const after = PLACES.filter((place) => place.file === file).reduce(
      (text, place) => writePlace(text, place, version),
      before,
    );
    if (after === before) return false;
    writeFileSync(resolve(ROOT, file), after);
    return true;
  });
  const what = changed.length === 0 ? "was there already" : `written to ${changed.join(", ")}`;
  console.log(`bump-version: ${version} ${what}`);
}

const args = process.argv.slice(2);
const [version = ""] = args;
if (args.length === 1 && version === "--check") {
  check();
} else if (args.length === 1 && isVersion(version)) {
  set(version);
} else {
  console.error("usage: bump-version.ts <X.Y.Z | X.Y.Z-alpha.N>  |  bump-version.ts --check");
  process.exitCode = 2;
}
