// Writes the lists that PRism reads to find its updates, from the releases on
// GitHub: latest.json for everyone and prerelease.json for people who run a
// pre-release. pages.yml puts them on GitHub Pages with the website.
//
// Usage, with `gh` signed in or GH_TOKEN set:
//   node scripts/update-lists.ts --out <folder>   -> writes both lists
//   node scripts/update-lists.ts --check <id>     -> is this release complete? A draft works too
//
// Run directly by Node, which strips the types.

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { allReleases, askReleases, PRISM } from "./lib/github.ts";
import { keyId, offer, offers, type Release, signatureFiles, versionOf } from "./lib/updates.ts";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const REPOSITORY = process.env.GITHUB_REPOSITORY ?? PRISM;

function signaturesOf(release: Release): ReadonlyMap<string, string> {
  const wanted = new Set(signatureFiles(versionOf(release)));
  return new Map(
    release.assets
      .filter((asset) => wanted.has(asset.name))
      .map(({ id, name }) => [
        name,
        askReleases(REPOSITORY, `/assets/${id}`, "--header", "Accept: application/octet-stream"),
      ]),
  );
}

function write(folder: string): void {
  const lists = offers(allReleases(REPOSITORY));
  mkdirSync(folder, { recursive: true });
  if (lists.size === 0) console.log("update-lists: no release yet, so no list");
  for (const [list, release] of lists) {
    const text = JSON.stringify(offer(release, signaturesOf(release)), null, 2);
    writeFileSync(resolve(folder, list), `${text}\n`);
    console.log(`update-lists: ${list} offers ${release.tag_name}`);
  }
}

/** Every kind of installation has its file, and PRism's own key signed all of them. */
function check(id: string): void {
  const release = JSON.parse(askReleases(REPOSITORY, `/${id}`)) as Release;
  const signatures = signaturesOf(release);
  offer(release, signatures);
  const config = JSON.parse(readFileSync(resolve(ROOT, "src-tauri/tauri.conf.json"), "utf8"));
  const key = keyId(config.plugins.updater.pubkey);
  const foreign = [...signatures].filter(([, signature]) => keyId(signature) !== key);
  if (foreign.length > 0) {
    throw new Error(`another key than PRism's signed ${foreign.map(([name]) => name).join(", ")}`);
  }
  console.log(`update-lists: ${release.tag_name} has all ${signatures.size} updates, signed by PRism's key`);
}

const [mode, value, ...rest] = process.argv.slice(2);
if (mode === "--out" && value !== undefined && rest.length === 0) {
  write(value);
} else if (mode === "--check" && value !== undefined && rest.length === 0) {
  check(value);
} else {
  console.error("usage: update-lists.ts --out <folder>  |  update-lists.ts --check <release id>");
  process.exitCode = 2;
}
