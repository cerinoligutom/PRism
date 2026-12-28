// The lists that PRism reads to find its updates, in the format of Tauri's updater.

import { compareVersions } from "../../src/lib/semver.ts";
import { isPrerelease, isVersion, PRERELEASE_LIST, RELEASE_LIST } from "./versions.ts";

/** What GitHub says about a release, as far as it matters here. */
export interface Release {
  readonly tag_name: string;
  readonly draft: boolean;
  readonly prerelease: boolean;
  readonly published_at: string | null;
  readonly body: string | null;
  readonly assets: readonly {
    readonly id: number;
    readonly name: string;
    /** In bytes. */
    readonly size: number;
    readonly browser_download_url: string;
  }[];
}

export interface Offer {
  readonly version: string;
  readonly notes: string;
  readonly pub_date: string | null;
  readonly platforms: Readonly<Record<string, { readonly url: string; readonly signature: string }>>;
}

/**
 * The file that updates each kind of installation. An installed PRism asks for
 * its own kind first and then for its system alone, such as `linux-x86_64`.
 * That second entry is left out on purpose: it would give a .deb installation
 * an AppImage.
 */
const FILES: Readonly<Record<string, (version: string) => string>> = {
  "darwin-aarch64-app": (version) => `PRism_${version}_aarch64.app.tar.gz`,
  "darwin-x86_64-app": (version) => `PRism_${version}_x64.app.tar.gz`,
  "windows-x86_64-nsis": (version) => `PRism_${version}_x64-setup.exe`,
  "windows-x86_64-msi": (version) => `PRism_${version}_x64_en-US.msi`,
  "linux-x86_64-appimage": (version) => `PRism_${version}_amd64.AppImage`,
  "linux-x86_64-deb": (version) => `PRism_${version}_amd64.deb`,
  "linux-x86_64-rpm": (version) => `PRism-${version}-1.x86_64.rpm`,
};

export const versionOf = (release: Release): string => release.tag_name.replace(/^v/, "");

export const signatureFiles = (version: string): string[] =>
  Object.values(FILES).map((file) => `${file(version)}.sig`);

/** The release that each list offers. */
export function offers(releases: readonly Release[]): ReadonlyMap<string, Release> {
  const newestFirst = releases
    .filter((release) => !release.draft && isVersion(versionOf(release)))
    .sort((a, b) => compareVersions(versionOf(b), versionOf(a)));
  const newestRelease = newestFirst.find(
    (release) => !release.prerelease && !isPrerelease(versionOf(release)),
  );
  const lists = new Map<string, Release>();
  if (newestRelease !== undefined) lists.set(RELEASE_LIST, newestRelease);
  if (newestFirst[0] !== undefined) lists.set(PRERELEASE_LIST, newestFirst[0]);
  return lists;
}

/** What a list says about a release. Fails when a kind of installation would have no update. */
export function offer(release: Release, signatures: ReadonlyMap<string, string>): Offer {
  const version = versionOf(release);
  const missing: string[] = [];
  const platforms = Object.fromEntries(
    Object.entries(FILES).map(([kind, file]) => {
      const name = file(version);
      const url = release.assets.find((asset) => asset.name === name)?.browser_download_url;
      const signature = signatures.get(`${name}.sig`);
      if (url === undefined) missing.push(name);
      if (signature === undefined) missing.push(`${name}.sig`);
      return [kind, { url: url ?? "", signature: signature?.trim() ?? "" }];
    }),
  );
  if (missing.length > 0) throw new Error(`${release.tag_name} lacks ${missing.join(", ")}`);
  return { version, notes: release.body ?? "", pub_date: release.published_at, platforms };
}

/**
 * Which key a public key or a signature belongs to. Both are minisign's text in
 * Base64: a comment, then a line of Base64 with two bytes for the algorithm and
 * eight for the key.
 */
export function keyId(text: string): string {
  const line = Buffer.from(text, "base64").toString("utf8").split("\n")[1] ?? "";
  const id = Buffer.from(line, "base64").subarray(2, 10);
  if (id.length !== 8) throw new Error(`"${text.slice(0, 40)}" is no key and no signature`);
  return id.toString("hex");
}
