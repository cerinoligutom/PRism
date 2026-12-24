// Sync the SemVer across package.json, src-tauri/Cargo.toml,
// src-tauri/tauri.conf.json, and the prism and prism-core packages in
// src-tauri/Cargo.lock. Each toolchain reads its own file, and CI and
// orca.yaml use the lock file as it is.
//
// Usage:
//   pnpm bump-version 2.0.0     -> writes 2.0.0 into all five
//   pnpm check-version          -> CI guard; non-zero exit on drift
//
// Run directly by Node, which strips the types (see the pnpm scripts).

import { readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, "..");

const PACKAGE_JSON = resolve(ROOT, "package.json");
const CARGO_TOML = resolve(ROOT, "src-tauri/Cargo.toml");
const TAURI_CONF = resolve(ROOT, "src-tauri/tauri.conf.json");
const CARGO_LOCK = resolve(ROOT, "src-tauri/Cargo.lock");
const LOCK_PACKAGES = ["prism", "prism-core"] as const;

// Bare SemVer. Pre-release / build metadata stay out until a real rc.N tag
// forces the conversation; revise SEMVER_RE then.
const SEMVER_RE = /^\d+\.\d+\.\d+$/;

interface CliArgs {
  readonly target: string;
  readonly check: boolean;
}

function fail(msg: string): never {
  console.error(`bump-version: ${msg}`);
  process.exit(2);
}

function parseArgs(argv: readonly string[]): CliArgs {
  const tokens = argv.slice(2);
  const positional = tokens.filter((a) => !a.startsWith("--"));
  const flags = new Set(tokens.filter((a) => a.startsWith("--")));
  const check = flags.has("--check");
  const target = positional[0] ?? "";

  if (check && target !== "") {
    fail("--check takes no version argument");
  }
  if (!check && !SEMVER_RE.test(target)) {
    fail("usage: bump-version.ts <X.Y.Z>  |  bump-version.ts --check");
  }
  return { target, check };
}

async function readPackageJsonVersion(): Promise<string> {
  const txt = await readFile(PACKAGE_JSON, "utf8");
  const json = JSON.parse(txt) as { version?: unknown };
  if (typeof json.version !== "string") {
    fail("package.json: version not a string");
  }
  return json.version;
}

async function writePackageJsonVersion(version: string): Promise<boolean> {
  // String-replace so key order + trailing newline + formatting stay
  // byte-stable. JSON.stringify would re-flow the whole file.
  const txt = await readFile(PACKAGE_JSON, "utf8");
  const replaced = txt.replace(
    /(^\s*"version"\s*:\s*")[^"]+(")/m,
    (_match, p1: string, p2: string) => `${p1}${version}${p2}`,
  );
  if (replaced === txt) return false;
  await writeFile(PACKAGE_JSON, replaced, "utf8");
  return true;
}

async function readCargoVersion(): Promise<string> {
  const txt = await readFile(CARGO_TOML, "utf8");
  // Anchored to a line start so the [package] version doesn't pick up
  // dependency `version = "..."` lines.
  const match = txt.match(/^version\s*=\s*"([^"]+)"\s*$/m);
  if (match === null) fail("Cargo.toml: no top-level version key");
  return match[1];
}

async function writeCargoVersion(version: string): Promise<boolean> {
  const txt = await readFile(CARGO_TOML, "utf8");
  const replaced = txt.replace(
    /^(version\s*=\s*")[^"]+(")/m,
    (_match, p1: string, p2: string) => `${p1}${version}${p2}`,
  );
  if (replaced === txt) return false;
  await writeFile(CARGO_TOML, replaced, "utf8");
  return true;
}

async function readTauriConfVersion(): Promise<string> {
  const txt = await readFile(TAURI_CONF, "utf8");
  const json = JSON.parse(txt) as { version?: unknown };
  if (typeof json.version !== "string") {
    fail("tauri.conf.json: version not a string");
  }
  return json.version;
}

async function writeTauriConfVersion(version: string): Promise<boolean> {
  const txt = await readFile(TAURI_CONF, "utf8");
  const replaced = txt.replace(
    /(^\s*"version"\s*:\s*")[^"]+(")/m,
    (_match, p1: string, p2: string) => `${p1}${version}${p2}`,
  );
  if (replaced === txt) return false;
  await writeFile(TAURI_CONF, replaced, "utf8");
  return true;
}

function lockPackageRe(name: string): RegExp {
  // The package name is fixed in LOCK_PACKAGES, but escape it anyway.
  const escaped = name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return new RegExp(
    `(\\[\\[package\\]\\]\\nname = "${escaped}"\\nversion = ")([^"]+)(")`,
    "m",
  );
}

function readLockPackageVersion(txt: string, name: string): string {
  const match = txt.match(lockPackageRe(name));
  if (match === null) fail(`Cargo.lock: no package ${name}`);
  return match[2];
}

async function readCargoLockVersions(): Promise<readonly [string, string]> {
  const txt = await readFile(CARGO_LOCK, "utf8");
  return [
    readLockPackageVersion(txt, LOCK_PACKAGES[0]),
    readLockPackageVersion(txt, LOCK_PACKAGES[1]),
  ];
}

async function writeCargoLockVersions(version: string): Promise<boolean> {
  const txt = await readFile(CARGO_LOCK, "utf8");
  let replaced = txt;
  for (const name of LOCK_PACKAGES) {
    const re = lockPackageRe(name);
    if (!re.test(replaced)) fail(`Cargo.lock: no package ${name}`);
    replaced = replaced.replace(
      re,
      (_match, p1: string, _old: string, p2: string) => `${p1}${version}${p2}`,
    );
  }
  if (replaced === txt) return false;
  await writeFile(CARGO_LOCK, replaced, "utf8");
  return true;
}

async function runCheck(): Promise<never> {
  const [pkg, cargo, tauri, lock] = await Promise.all([
    readPackageJsonVersion(),
    readCargoVersion(),
    readTauriConfVersion(),
    readCargoLockVersions(),
  ]);
  if (pkg === cargo && cargo === tauri && tauri === lock[0] && lock[0] === lock[1]) {
    console.log(`bump-version: all five at v${pkg}`);
    process.exit(0);
  }
  console.error("bump-version: version drift detected");
  console.error(`  package.json:                 v${pkg}`);
  console.error(`  src-tauri/Cargo.toml:         v${cargo}`);
  console.error(`  src-tauri/tauri.conf.json:    v${tauri}`);
  console.error(`  src-tauri/Cargo.lock prism:   v${lock[0]}`);
  console.error(`  src-tauri/Cargo.lock core:    v${lock[1]}`);
  process.exit(1);
}

async function runSet(target: string): Promise<never> {
  const [pkgChanged, cargoChanged, tauriChanged, lockChanged] = await Promise.all([
    writePackageJsonVersion(target),
    writeCargoVersion(target),
    writeTauriConfVersion(target),
    writeCargoLockVersions(target),
  ]);

  const changes: string[] = [];
  if (pkgChanged) changes.push("package.json");
  if (cargoChanged) changes.push("src-tauri/Cargo.toml");
  if (tauriChanged) changes.push("src-tauri/tauri.conf.json");
  if (lockChanged) changes.push("src-tauri/Cargo.lock");

  if (changes.length === 0) {
    console.log(`bump-version: already at v${target}`);
    process.exit(0);
  }
  console.log(`bump-version: wrote v${target} -> ${changes.join(", ")}`);
  process.exit(0);
}

const { target, check } = parseArgs(process.argv);
if (check) {
  await runCheck();
} else {
  await runSet(target);
}
