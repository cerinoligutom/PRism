import { describe, expect, it } from "vitest";

import {
  baseFromWebsiteUrl,
  cssUrls,
  normalizeBase,
  parseSrcset,
  resolveLink,
  resolveLocalPath,
  resolveResource,
} from "./site-links.ts";

describe("base addresses", () => {
  it("normalises a base to start and end with a slash", () => {
    expect(normalizeBase("/PRism")).toBe("/PRism/");
    expect(normalizeBase("/PRism/")).toBe("/PRism/");
    expect(normalizeBase("/")).toBe("/");
  });

  it("takes the base from WEBSITE_URL", () => {
    expect(baseFromWebsiteUrl("https://cerinoligutom.github.io/PRism")).toBe("/PRism/");
    expect(baseFromWebsiteUrl("https://cerinoligutom.github.io/PRism/")).toBe("/PRism/");
    expect(baseFromWebsiteUrl("http://localhost:4173")).toBe("/");
  });
});

describe("links", () => {
  it.each([
    ["/PRism/docs/install", "docs/install.html"],
    ["/PRism/docs/install.html", "docs/install.html"],
    ["/PRism/docs/install/", "docs/install/index.html"],
    ["/PRism/", "index.html"],
    ["/PRism", "index.html"],
    ["/PRism/shots/window-light.webp", "shots/window-light.webp"],
    ["../shots/window-light.webp", "shots/window-light.webp"],
  ])("maps %s with the base /PRism/ to %s", (address, file) => {
    expect(resolveLocalPath(address, "docs/install.html", "/PRism/")).toBe(file);
  });

  it.each([
    ["/docs/install", "docs/install.html"],
    ["/docs/install.html", "docs/install.html"],
    ["/docs/install/", "docs/install/index.html"],
    ["/", "index.html"],
    ["/shots/window-light.webp", "shots/window-light.webp"],
    ["../shots/window-light.webp", "shots/window-light.webp"],
  ])("maps %s with the base / to %s", (address, file) => {
    expect(resolveLocalPath(address, "docs/install.html", "/")).toBe(file);
  });

  it.each(["/docs/install", "/", "/shots/window-light.webp", "../../../docs/install"])(
    "returns null for %s, which leaves the base /PRism/",
    (address) => {
      expect(resolveLocalPath(address, "docs/install.html", "/PRism/")).toBeNull();
    },
  );

  it("keeps the part after the hash, also for a link on the same page", () => {
    expect(resolveLink("/PRism/docs/install#windows", "index.html", "/PRism/")).toEqual({
      kind: "local",
      path: "docs/install.html",
      fragment: "windows",
    });
    expect(resolveLink("#content", "docs/install.html", "/PRism/")).toEqual({
      kind: "local",
      path: "docs/install.html",
      fragment: "content",
    });
  });

  it("says when a link leaves the base", () => {
    expect(resolveLink("/docs/install", "index.html", "/PRism/")).toEqual({ kind: "leaves" });
    expect(resolveLink("../../../docs/install", "docs/install.html", "/PRism/")).toEqual({
      kind: "leaves",
    });
  });

  it.each(["https://example.test/x", "http://example.test", "//cdn.example.test/x", "mailto:a@b.test"])(
    "leaves %s alone",
    (address) => {
      expect(resolveLink(address, "index.html", "/")).toBeNull();
    },
  );
});

describe("resources", () => {
  it("resolves files, external addresses, inline data and empty addresses", () => {
    expect(resolveResource("/PRism/assets/style.css", "index.html", "/PRism/")).toEqual({
      kind: "local",
      path: "assets/style.css",
    });
    expect(resolveResource("/assets/style.css", "index.html", "/PRism/")).toEqual({
      kind: "leaves",
    });
    expect(resolveResource("https://cdn.example.test/app.js", "index.html", "/")).toEqual({
      kind: "remote",
    });
    expect(resolveResource("data:image/png;base64,abc", "index.html", "/")).toEqual({
      kind: "inline",
    });
    expect(resolveResource("", "index.html", "/")).toEqual({ kind: "empty" });
  });

  it("reads each address in a srcset", () => {
    expect(parseSrcset("/shots/a.webp 1x, /shots/b.webp 2x")).toEqual([
      "/shots/a.webp",
      "/shots/b.webp",
    ]);
    expect(parseSrcset("/shots/a.webp")).toEqual(["/shots/a.webp"]);
    expect(parseSrcset("data:image/png;base64,a,b 1x, /shots/b.webp 2x")).toEqual([
      "data:image/png;base64,a,b",
      "/shots/b.webp",
    ]);
  });

  it("reads every url in a stylesheet", () => {
    const css = `
      /* url(/ignored.png) */
      @font-face { src: url("/PRism/assets/font.woff2") format("woff2"); }
      .a { background: url('../shots/a.webp'); }
      .b { background: url(/PRism/assets/b.png); }
    `;
    expect(cssUrls(css)).toEqual([
      "/PRism/assets/font.woff2",
      "../shots/a.webp",
      "/PRism/assets/b.png",
    ]);
  });
});
