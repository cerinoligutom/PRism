import { describe, expect, it } from "vitest";

import { keyId, offer, offers, type Release, signatureFiles } from "./updates.ts";

/** A published release with every file, unless told otherwise. */
function release(version: string, changes: Partial<Release> = {}): Release {
  const files = signatureFiles(version).flatMap((name) => [name.replace(/\.sig$/, ""), name]);
  return {
    tag_name: `v${version}`,
    draft: false,
    prerelease: version.includes("-"),
    published_at: "2026-12-25T10:00:00Z",
    body: `What changed in ${version}`,
    assets: files.map((name, id) => ({
      id,
      name,
      size: 1,
      browser_download_url: `https://example.test/v${version}/${name}`,
    })),
    ...changes,
  };
}

const signatures = (version: string): Map<string, string> =>
  new Map(signatureFiles(version).map((name) => [name, `signature of ${name}\n`]));

const versions = (releases: readonly Release[]): Record<string, string> =>
  Object.fromEntries([...offers(releases)].map(([list, { tag_name }]) => [list, tag_name]));

describe("offers", () => {
  it("offers the newest release to everyone and the newest version to those on a pre-release", () => {
    expect(versions([release("2.0.1"), release("2.1.0-alpha.1"), release("2.0.0")])).toEqual({
      "latest.json": "v2.0.1",
      "prerelease.json": "v2.1.0-alpha.1",
    });
  });

  it("takes people on a pre-release along to the release", () => {
    expect(versions([release("2.0.0-alpha.2"), release("2.0.0")])).toEqual({
      "latest.json": "v2.0.0",
      "prerelease.json": "v2.0.0",
    });
  });

  it("has nothing for everyone while there are only pre-releases", () => {
    expect(versions([release("2.0.0-alpha.2"), release("2.0.0-alpha.10")])).toEqual({
      "prerelease.json": "v2.0.0-alpha.10",
    });
  });

  it.each([
    ["a draft", release("3.0.0", { draft: true })],
    ["a tag that is no version", release("3.0.0", { tag_name: "nightly" })],
  ])("leaves out %s", (_name, other) => {
    expect(versions([other, release("2.0.0")])).toEqual({
      "latest.json": "v2.0.0",
      "prerelease.json": "v2.0.0",
    });
  });

  it.each([
    ["a release marked as a pre-release", release("3.0.0", { prerelease: true })],
    ["an alpha not marked as one", release("3.0.0-alpha.1", { prerelease: false })],
  ])("never offers everyone %s", (_name, other) => {
    expect(versions([other, release("2.0.0")])["latest.json"]).toBe("v2.0.0");
  });
});

describe("offer", () => {
  it("has the version, the notes and the date", () => {
    expect(offer(release("2.1.0"), signatures("2.1.0"))).toMatchObject({
      version: "2.1.0",
      notes: "What changed in 2.1.0",
      pub_date: "2026-12-25T10:00:00Z",
    });
  });

  it.each([
    ["darwin-aarch64-app", "PRism_2.1.0-alpha.1_aarch64.app.tar.gz"],
    ["darwin-x86_64-app", "PRism_2.1.0-alpha.1_x64.app.tar.gz"],
    ["windows-x86_64-nsis", "PRism_2.1.0-alpha.1_x64-setup.exe"],
    ["windows-x86_64-msi", "PRism_2.1.0-alpha.1_x64_en-US.msi"],
    ["linux-x86_64-appimage", "PRism_2.1.0-alpha.1_amd64.AppImage"],
    ["linux-x86_64-deb", "PRism_2.1.0-alpha.1_amd64.deb"],
    ["linux-x86_64-rpm", "PRism-2.1.0-alpha.1-1.x86_64.rpm"],
  ])("gives %s its own kind of file", (kind, file) => {
    const { platforms } = offer(release("2.1.0-alpha.1"), signatures("2.1.0-alpha.1"));
    expect(platforms[kind]).toEqual({
      url: `https://example.test/v2.1.0-alpha.1/${file}`,
      signature: `signature of ${file}.sig`,
    });
  });

  it("has no entry for an unknown kind, which would get the wrong file", () => {
    const { platforms } = offer(release("2.1.0"), signatures("2.1.0"));
    expect(Object.keys(platforms)).toHaveLength(7);
  });

  it("names every file that is missing", () => {
    const complete = release("2.1.0");
    const assets = complete.assets.filter(({ name }) => !name.endsWith(".msi"));
    const some = signatures("2.1.0");
    some.delete("PRism_2.1.0_amd64.deb.sig");
    expect(() => offer({ ...complete, assets }, some)).toThrow(
      "v2.1.0 lacks PRism_2.1.0_x64_en-US.msi, PRism_2.1.0_amd64.deb.sig",
    );
  });
});

describe("keyId", () => {
  const encode = (algorithm: string, id: number, length: number): string =>
    btoa(
      `untrusted comment: made up\n${btoa(algorithm + String.fromCharCode(id).repeat(8) + "x".repeat(length))}\n`,
    );

  it("is the same in a public key and in what its private half signed", () => {
    expect(keyId(encode("ED", 7, 64))).toBe(keyId(encode("Ed", 7, 32)));
    expect(keyId(encode("ED", 7, 64))).not.toBe(keyId(encode("Ed", 8, 32)));
  });

  it("refuses what is no key", () => {
    expect(() => keyId("REPLACE_WITH_GENERATED_PUBLIC_KEY")).toThrow("is no key and no signature");
  });
});
