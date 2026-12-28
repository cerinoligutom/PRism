// The files on the website's download list, from the releases on GitHub.

import { offers, type Release, versionOf } from "./updates.ts";
import { isPrerelease, PRERELEASE_LIST, RELEASE_LIST } from "./versions.ts";

const FILES = {
  "macos-arm": (version: string) => `PRism_${version}_aarch64.dmg`,
  "macos-intel": (version: string) => `PRism_${version}_x64.dmg`,
  "windows-user": (version: string) => `PRism_${version}_x64-setup.exe`,
  "windows-all": (version: string) => `PRism_${version}_x64_en-US.msi`,
  "linux-deb": (version: string) => `PRism_${version}_amd64.deb`,
  "linux-rpm": (version: string) => `PRism-${version}-1.x86_64.rpm`,
  "linux-appimage": (version: string) => `PRism_${version}_amd64.AppImage`,
} as const;

export type DownloadKind = keyof typeof FILES;

export interface DownloadFile {
  readonly name: string;
  readonly url: string;
  readonly bytes: number;
}

export interface Downloads {
  readonly version: string;
  /** Whether it's a pre-release, such as an alpha. */
  readonly prerelease: boolean;
  readonly files: Readonly<Record<DownloadKind, DownloadFile>>;
}

/** The newest release for everyone. As long as there's none, the newest pre-release. */
export function offered(releases: readonly Release[]): Release {
  const lists = offers(releases);
  const release = lists.get(RELEASE_LIST) ?? lists.get(PRERELEASE_LIST);
  if (release === undefined) throw new Error("There's no release to download");
  return release;
}

export function downloads(releases: readonly Release[]): Downloads {
  const release = offered(releases);
  const version = versionOf(release);
  const file = (kind: DownloadKind): DownloadFile => {
    const name = FILES[kind](version);
    const asset = release.assets.find((candidate) => candidate.name === name);
    if (asset === undefined) throw new Error(`${release.tag_name} lacks ${name}`);
    return { name, url: asset.browser_download_url, bytes: asset.size };
  };
  return {
    version,
    prerelease: release.prerelease || isPrerelease(version),
    files: {
      "macos-arm": file("macos-arm"),
      "macos-intel": file("macos-intel"),
      "windows-user": file("windows-user"),
      "windows-all": file("windows-all"),
      "linux-deb": file("linux-deb"),
      "linux-rpm": file("linux-rpm"),
      "linux-appimage": file("linux-appimage"),
    },
  };
}
