import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { LOGO } from "./logo";

describe("the logo outside the window", () => {
  it.each(["docs/design/logo-dark.svg", "docs/design/logo-light.svg", "src/assets/icon.svg"])(
    "is up to date in %s, or `pnpm artwork` has to run",
    (file) => {
      const picture = readFileSync(file, "utf8");
      const rays = [...picture.matchAll(/<line x1="([\d.]+)" y1="([\d.]+)" x2="([\d.]+)" y2="([\d.]+)" stroke="(#\w{6})"\/>/g)];

      expect(rays.map(([, x1, y1, x2, y2, stroke]) => ({ x1: Number(x1), y1: Number(y1), x2: Number(x2), y2: Number(y2), stroke }))).toEqual(LOGO.rays);
      expect(picture).toContain(`<path d="${LOGO.prism}"`);
    },
  );
});
