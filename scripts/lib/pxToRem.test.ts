import { join } from "node:path";

import postcss from "postcss";
import { describe, expect, it } from "vitest";

import { pxToRem } from "./pxToRem";

async function run(css: string): Promise<string> {
  const result = await postcss([pxToRem()]).process(css, { from: undefined });
  return result.css;
}

describe("pxToRem", () => {
  it.each([
    ["turns a length into rem", ".a { width: 16px; }", ".a { width: 1rem; }"],
    [
      "turns negative lengths and those in calc into rem",
      ".a { margin: -2px; width: calc(16px - var(--bar)); }",
      ".a { margin: -0.125rem; width: calc(1rem - var(--bar)); }",
    ],
    [
      "turns custom properties into rem",
      ":root { --bar: 10px; --pad: calc(16px - var(--bar)); }",
      ":root { --bar: 0.625rem; --pad: calc(1rem - var(--bar)); }",
    ],
    [
      "leaves names that look like lengths",
      ":root { --s-4px: 4px; --x: var(--x-10px); }",
      ":root { --s-4px: 0.25rem; --x: var(--x-10px); }",
    ],
    [
      "leaves lengths of up to 1px",
      ".a { border: 1px solid; margin: -1px 0px 0.5px 1.5px; }",
      ".a { border: 1px solid; margin: -1px 0px 0.5px 0.09375rem; }",
    ],
    [
      "leaves strokes",
      "path { stroke-width: 2px; stroke-dasharray: 4px 2px; stroke: 10px; }",
      "path { stroke-width: 2px; stroke-dasharray: 4px 2px; stroke: 10px; }",
    ],
    [
      "leaves the root's font size",
      'html { font-size: 16px; } :root { font-size: 18px; } html[data-text-size="large"] { font-size: 18px; }',
      'html { font-size: 16px; } :root { font-size: 18px; } html[data-text-size="large"] { font-size: 18px; }',
    ],
    [
      "turns another element's font size into rem",
      "body { font-size: 16px; } .a { font-size: 18px; }",
      "body { font-size: 1rem; } .a { font-size: 1.125rem; }",
    ],
    [
      "turns a container condition into rem",
      "@container (width < 780px) { .a { padding: 16px; } }",
      "@container (width < 48.75rem) { .a { padding: 1rem; } }",
    ],
    [
      "turns a named container condition into rem",
      "@container shell (width < 1120px) { .a { gap: 8px; } }",
      "@container shell (width < 70rem) { .a { gap: 0.5rem; } }",
    ],
    [
      "leaves a media query without sizes",
      "@media (prefers-reduced-motion: reduce) { .a { transition: none; } }",
      "@media (prefers-reduced-motion: reduce) { .a { transition: none; } }",
    ],
  ])("%s", async (_name, input, expected) => {
    expect(await run(input)).toBe(expected);
  });

  it.each([
    ["@media (max-width: 600px) { .a { color: red; } }"],
    ["@media (min-height: 400px) { .a { color: red; } }"],
  ])("rejects a media query with a size: %s", async (css) => {
    await expect(run(css)).rejects.toThrow(/container query/);
  });

  it.each([
    ["turns a file in the folder into rem", join("src", "components", "Row.vue"), "1rem"],
    ["leaves a file in another folder", join("website", "home.css"), "16px"],
    ["leaves a folder whose name starts the same", join("src-tauri", "page.css"), "16px"],
    ["leaves styles that aren't from a file", undefined, "16px"],
  ])("with a folder: %s", async (_name, file, width) => {
    const app = join(import.meta.dirname, "src");
    const from = file === undefined ? undefined : join(import.meta.dirname, file);

    const result = await postcss([pxToRem({ within: app })]).process(".a { width: 16px; }", { from });

    expect(result.css).toBe(`.a { width: ${width}; }`);
  });

  it("leaves the media queries of other folders alone", async () => {
    const css = "@media (width < 992px) { .a { width: 16px; } }";

    const result = await postcss([pxToRem({ within: join(import.meta.dirname, "src") })]).process(css, {
      from: join(import.meta.dirname, "website", "home.css"),
    });

    expect(result.css).toBe(css);
  });
});
