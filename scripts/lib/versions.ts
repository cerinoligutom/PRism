// Every place that holds PRism's version, or something that follows from it.

/** 2.0.0, or a pre-release such as 2.0.0-alpha.1. */
const VERSION_RE = /^(\d+\.\d+\.\d+)(?:-[a-z]+\.(\d+))?$/;

export function isVersion(text: string): boolean {
  return VERSION_RE.test(text);
}

export function isPrerelease(version: string): boolean {
  return version.includes("-");
}

/** Windows Installer only takes numbers, so 2.0.0-alpha.1 becomes 2.0.0.1. */
function windowsVersion(version: string): string {
  const [, release = version, count] = VERSION_RE.exec(version) ?? [];
  return count === undefined ? release : `${release}.${count}`;
}

/** The list that offers the newest release. */
export const RELEASE_LIST = "latest.json";

/** The list that offers the newest version of any kind, for people who run a pre-release. */
export const PRERELEASE_LIST = "prerelease.json";

export interface Place {
  readonly name: string;
  readonly file: string;
  /** The value is the second of three groups. */
  readonly pattern: RegExp;
  readonly value: (version: string) => string;
}

const same = (version: string): string => version;

const lockEntry = (name: string): Place => ({
  name: `Cargo.lock, ${name}`,
  file: "src-tauri/Cargo.lock",
  pattern: new RegExp(`(\\[\\[package\\]\\]\\nname = "${name}"\\nversion = ")([^"]+)(")`),
  value: same,
});

export const PLACES: readonly Place[] = [
  {
    name: "package.json",
    file: "package.json",
    pattern: /^(\s*"version"\s*:\s*")([^"]+)(")/m,
    value: same,
  },
  {
    // At the start of a line, unlike the versions of dependencies.
    name: "Cargo.toml",
    file: "src-tauri/Cargo.toml",
    pattern: /^(version\s*=\s*")([^"]+)(")/m,
    value: same,
  },
  lockEntry("prism"),
  lockEntry("prism-core"),
  {
    name: "tauri.conf.json",
    file: "src-tauri/tauri.conf.json",
    pattern: /^(\s*"version"\s*:\s*")([^"]+)(")/m,
    value: same,
  },
  {
    name: "tauri.conf.json, .msi",
    file: "src-tauri/tauri.conf.json",
    pattern: /("wix"\s*:\s*\{\s*"version"\s*:\s*")([^"]+)(")/,
    value: windowsVersion,
  },
  {
    name: "tauri.conf.json, updates",
    file: "src-tauri/tauri.conf.json",
    pattern: /("endpoints"\s*:\s*\[\s*"https:\/\/[^"]+\/)([^"/]+)(")/,
    value: (version) => (isPrerelease(version) ? PRERELEASE_LIST : RELEASE_LIST),
  },
];

export function readPlace(text: string, place: Place): string {
  const value = place.pattern.exec(text)?.[2];
  if (value === undefined) throw new Error(`${place.name}: no version found`);
  return value;
}

/** Replaces the value alone, so that the rest of the file keeps its layout. */
export function writePlace(text: string, place: Place, version: string): string {
  readPlace(text, place);
  return text.replace(
    place.pattern,
    (_match, before: string, _old: string, after: string) =>
      `${before}${place.value(version)}${after}`,
  );
}
