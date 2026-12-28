import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import postcss from "postcss";
import { describe, expect, it } from "vitest";

import { systemTheme } from "./systemTheme";

function run(css: string): Promise<string> {
  return postcss([systemTheme()])
    .process(css, { from: undefined })
    .then((result) => result.css);
}

function squash(css: string): string {
  return css.replace(/\s+/g, "");
}

describe("systemTheme", () => {
  it("copies a light rule for a light system and for print", async () => {
    const css = `:root[data-theme="light"] {
  --x: 1;
}
`;
    expect(squash(await run(css))).toBe(
      squash(`:root[data-theme="light"] {
  --x: 1;
}
@media (prefers-color-scheme: light) {
  :root:not([data-theme]) { --x: 1; }
}
@media print {
  :root:not([data-theme="light"]) { --x: 1; }
}
`),
    );
  });

  it("keeps the rule in its place and puts both copies right behind it", async () => {
    const css = `.a { color: red; }
:root[data-theme="light"] .glow { --l: 0.87; }
.b { color: blue; }
`;
    const result = await run(css);
    expect(squash(result)).toContain(
      squash(`:root[data-theme="light"] .glow { --l: 0.87; }
@media (prefers-color-scheme: light) {
  :root:not([data-theme]) .glow { --l: 0.87; }
}
@media print {
  :root:not([data-theme="light"]) .glow { --l: 0.87; }
}
.b { color: blue; }`),
    );
  });

  it("copies only the light selectors of a list", async () => {
    const css = `:root, :root[data-theme="light"] { --x: Canvas; }
`;
    const result = await run(css);
    expect(squash(result)).toContain(squash(`:root, :root[data-theme="light"] { --x: Canvas; }`));
    expect(squash(result)).toContain(
      squash(`@media (prefers-color-scheme: light) { :root:not([data-theme]) { --x: Canvas; } }`),
    );
    expect(squash(result)).toContain(
      squash(`@media print { :root:not([data-theme="light"]) { --x: Canvas; } }`),
    );
  });

  it("puts the copies inside a surrounding at-rule", async () => {
    const css = `@media (forced-colors: active) {
  :root[data-theme="light"] { --x: 1; }
}
`;
    const result = await run(css);
    expect(squash(result)).toContain(
      squash(`@media (forced-colors: active) {
  :root[data-theme="light"] { --x: 1; }
  @media (prefers-color-scheme: light) {
    :root:not([data-theme]) { --x: 1; }
  }
  @media print {
    :root:not([data-theme="light"]) { --x: 1; }
  }
}`),
    );
  });

  it("leaves CSS without a light rule byte for byte the same", async () => {
    const css = `/* a comment */
.a {
  color: red;
}

@media (forced-colors: active) {
  :root, :root[data-theme="dark"] { --x: Canvas; }
}
`;
    expect(await run(css)).toBe(css);
  });
});

function themeFiles(directory: string): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return themeFiles(path);
    return /\.(?:vue|css|ts)$/.test(entry.name) ? [path] : [];
  });
}

describe("theme styles", () => {
  it("never asks the system for the theme, except in useTheme.ts", () => {
    const theme = resolve(process.cwd(), "website/.vitepress/theme");
    const offenders = themeFiles(theme).filter(
      (path) =>
        !path.endsWith("/useTheme.ts") &&
        readFileSync(path, "utf8").includes("prefers-color-scheme"),
    );
    expect(offenders).toEqual([]);
  });
});
