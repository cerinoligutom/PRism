// Takes pictures of PRism in dark and light.
//
// `overview` goes to docs/screenshots/ on a coloured backdrop, because that's
// what the README shows. The website's bare cuts, without a backdrop, go to
// website/public/shots/ at double resolution as WebP with quality 92, and their
// sizes go to website/.vitepress/shots.json. The full run also writes
// website/public/social.png, the card other sites show for a link to PRism.
//
// `menu`, `menu-list` and `note` are in website/public/shots/ and shots.json
// too, but they show the real app on macOS, so a browser can't take them. This
// script leaves them alone; take them again by hand when they change.
//
// Usage:
//   pnpm screenshots              # every picture, and the social card
//   pnpm screenshots stats window # only the named pictures
//
// Run it after changing what the pictures show, and commit what it writes. Run
// directly by Node, which strips the types (see the pnpm script).

import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { createServer } from "vite";
import type { Browser } from "playwright-core";
import { pickPictures, type Picture } from "./lib/shotPictures.ts";
import {
  launchDocsBrowser,
  launchSiteBrowser,
  pictureCuts,
  THEMES,
  type Cut,
} from "./lib/shotCapture.ts";
import {
  composeDocs,
  DOCS_OUT,
  ROOT,
  SITE_OUT,
  writeShotsManifest,
  writeSitePicture,
  writeSocial,
} from "./lib/shotOutput.ts";
import { assertSameSize } from "./lib/shots.ts";

function checkSizes(picture: Picture, dark: readonly Cut[], light: readonly Cut[]): void {
  for (let index = 0; index < picture.parts.length; index += 1) {
    const left = dark[index];
    const right = light[index];
    if (left === undefined || right === undefined) {
      throw new Error(`${picture.name}: part ${index + 1} is missing`);
    }
    const name = picture.parts.length === 1 ? picture.name : `${picture.name} part ${index + 1}`;
    assertSameSize(name, left, right);
  }
}

async function main(): Promise<void> {
  const args = process.argv.slice(2);
  const pictures = pickPictures(args);
  mkdirSync(DOCS_OUT, { recursive: true });
  mkdirSync(SITE_OUT, { recursive: true });
  const server = await createServer({
    configFile: resolve(ROOT, "vite.config.ts"),
    logLevel: "error",
    server: { host: "127.0.0.1", port: 0, strictPort: false },
  });
  let docsBrowser: Browser | null = null;
  let siteBrowser: Browser | null = null;
  try {
    await server.listen();
    const baseUrl = server.resolvedUrls?.local[0];
    if (baseUrl === undefined) throw new Error("Vite didn't give a local address");
    const origin = new URL(baseUrl).origin;
    const updates: Record<string, { width: number; height: number }> = {};
    for (const picture of pictures) {
      const browser =
        picture.output === "docs"
          ? (docsBrowser ??= await launchDocsBrowser())
          : (siteBrowser ??= await launchSiteBrowser());
      const results = await Promise.all(
        THEMES.map((theme) => pictureCuts(browser, theme, origin, picture)),
      );
      const dark = results[0] ?? [];
      const light = results[1] ?? [];
      checkSizes(picture, dark, light);
      if (picture.output === "docs") {
        await composeDocs("dark", browser, picture, dark);
        await composeDocs("light", browser, picture, light);
      } else {
        const darkCut = dark[0];
        const lightCut = light[0];
        if (darkCut === undefined || lightCut === undefined) {
          throw new Error(`${picture.name} has no part`);
        }
        writeSitePicture(picture, "dark", darkCut);
        writeSitePicture(picture, "light", lightCut);
        updates[picture.name] = { width: darkCut.width, height: darkCut.height };
      }
    }
    writeShotsManifest(updates);
    if (args.length === 0) {
      await writeSocial(siteBrowser ??= await launchSiteBrowser());
    }
  } finally {
    await docsBrowser?.close();
    await siteBrowser?.close();
    await server.close();
  }
}

main().catch((error: unknown) => {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
});
