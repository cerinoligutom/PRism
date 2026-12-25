import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { LOGO } from "./logo";

const attributes = (part: object) => Object.entries(part).map(([name, value]) => `${name}="${value}"`).join(" ");

// `pnpm artwork` draws everything at once, so these two stand for the app icons and the installers too.
describe("the README's logo", () => {
  it.each(["docs/design/logo-dark.svg", "docs/design/logo-light.svg"])("is up to date in %s, or `pnpm artwork` has to run", (file) => {
    const parts = [...readFileSync(file, "utf8").matchAll(/<(?:g|line|path) ([^>]*?)\/?>/g)].map(([, part]) => part);

    expect(parts).toEqual([
      expect.stringContaining(`stroke-width="${LOGO.lineWidth}"`),
      expect.stringContaining(attributes(LOGO.light)),
      ...LOGO.rays.map(attributes),
      expect.stringContaining(`d="${LOGO.prism}"`),
    ]);
  });
});
