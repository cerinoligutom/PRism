import { describe, expect, it } from "vitest";

import { downloads } from "./downloads.ts";
import type { Release } from "./updates.ts";

const NAMES = [
  (version: string) => `PRism_${version}_aarch64.dmg`,
  (version: string) => `PRism_${version}_x64.dmg`,
  (version: string) => `PRism_${version}_x64-setup.exe`,
  (version: string) => `PRism_${version}_x64_en-US.msi`,
  (version: string) => `PRism_${version}_amd64.deb`,
  (version: string) => `PRism-${version}-1.x86_64.rpm`,
  (version: string) => `PRism_${version}_amd64.AppImage`,
];

function release(version: string, changes: Partial<Release> = {}): Release {
  return {
    tag_name: `v${version}`,
    draft: false,
    prerelease: version.includes("-"),
    published_at: "2026-12-25T10:00:00Z",
    body: "",
    assets: NAMES.map((name, id) => ({
      id,
      name: name(version),
      size: 1000 + id,
      browser_download_url: `https://example.test/v${version}/${name(version)}`,
    })),
    ...changes,
  };
}

describe("downloads", () => {
  it("offers the newest finished release, even when a newer pre-release is out", () => {
    const { version, prerelease } = downloads([release("2.1.0-alpha.1"), release("2.0.0")]);

    expect({ version, prerelease }).toEqual({ version: "2.0.0", prerelease: false });
  });

  it("offers the newest pre-release as long as nothing is finished", () => {
    const { version, prerelease } = downloads([release("2.0.0-alpha.9"), release("2.0.0-alpha.10")]);

    expect({ version, prerelease }).toEqual({ version: "2.0.0-alpha.10", prerelease: true });
  });

  it("has the address and the size of each file", () => {
    expect(downloads([release("2.0.0")]).files["linux-deb"]).toEqual({
      name: "PRism_2.0.0_amd64.deb",
      url: "https://example.test/v2.0.0/PRism_2.0.0_amd64.deb",
      bytes: 1004,
    });
  });

  it("fails when a file is missing, so the website never has a dead download", () => {
    const complete = release("2.0.0");
    const assets = complete.assets.filter(({ name }) => !name.endsWith(".msi"));

    expect(() => downloads([{ ...complete, assets }])).toThrow(
      "v2.0.0 lacks PRism_2.0.0_x64_en-US.msi",
    );
  });

  it("fails without a release", () => {
    expect(() => downloads([])).toThrow("no release");
  });
});
