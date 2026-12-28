import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import type { Browser } from "playwright-core";
import { SCALE, type Cut, type Theme } from "./shotCapture.ts";
import type { Picture } from "./shotPictures.ts";
import {
  formatShots,
  mergeShots,
  parseShots,
  type ShotManifest,
} from "./shots.ts";
import { SOCIAL_HEIGHT, SOCIAL_WIDTH, socialHtml } from "./social.ts";

export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
export const DOCS_OUT = resolve(ROOT, "docs/screenshots");
export const SITE_OUT = resolve(ROOT, "website/public/shots");
const SHOTS_JSON = resolve(ROOT, "website/.vitepress/shots.json");
const SOCIAL_PNG = resolve(ROOT, "website/public/social.png");
const FONT = resolve(
  ROOT,
  "node_modules/@fontsource-variable/mona-sans/files/mona-sans-latin-wght-normal.woff2",
);
const DOCS_QUALITY = 90;
const SOCIAL_MAX_BYTES = 400 * 1024;

const BASE_CSS = `
html, body { margin: 0; padding: 0; background: transparent; }
.backdrop { box-sizing: border-box; display: flex; align-items: center;
  justify-content: center; gap: 20px; border-radius: 14px; }
.backdrop img { display: block; border-radius: 10px; }`;

const BACKDROPS: Record<Theme, { readonly background: string; readonly shadow: string }> = {
  dark: {
    background: `
      radial-gradient(ellipse 45% 80% at 88% 0%, rgb(96 52 130 / 0.6), transparent),
      radial-gradient(ellipse 45% 80% at 8% 100%, rgb(24 72 124 / 0.6), transparent),
      radial-gradient(ellipse 40% 60% at 60% 75%, rgb(110 48 48 / 0.3), transparent),
      #16161f`,
    shadow: "0 0 0 1px rgb(255 255 255 / 0.14), 0 12px 32px rgb(0 0 0 / 0.45)",
  },
  light: {
    background: `
      radial-gradient(ellipse 45% 80% at 88% 0%, rgb(225 196 245 / 0.7), transparent),
      radial-gradient(ellipse 45% 80% at 8% 100%, rgb(182 214 255 / 0.7), transparent),
      radial-gradient(ellipse 40% 60% at 60% 75%, rgb(255 221 200 / 0.6), transparent),
      #eef0f5`,
    shadow: "0 0 0 1px rgb(20 16 40 / 0.14), 0 12px 32px rgb(20 16 40 / 0.14)",
  },
};

export async function composeDocs(
  theme: Theme,
  browser: Browser,
  picture: Picture,
  cuts: readonly Cut[],
): Promise<void> {
  const backdrop = picture.backdrop ?? { width: 880, room: 28 };
  const height = Math.max(...cuts.map((cut) => cut.height)) + backdrop.room * 2;
  const images = cuts
    .map((cut) => {
      const src = `data:image/png;base64,${cut.bytes.toString("base64")}`;
      return `<img src="${src}" width="${cut.width}" height="${cut.height}">`;
    })
    .join("");
  const { background, shadow } = BACKDROPS[theme];
  const css = `${BASE_CSS}
.backdrop { width: ${backdrop.width}px; padding: ${backdrop.room}px; background: ${background}; }
.backdrop img { box-shadow: ${shadow}; }`;
  const page = await browser.newPage({
    colorScheme: theme,
    deviceScaleFactor: SCALE,
    viewport: { width: backdrop.width, height },
  });
  try {
    const html = `<!doctype html><style>${css}</style><div class="backdrop">${images}</div>`;
    await page.setContent(html, { waitUntil: "load" });
    await page.evaluate(() =>
      Promise.all(Array.from(document.images, (img) => img.decode())),
    );
    const webp = await page.locator(".backdrop").screenshot({
      type: "webp",
      quality: DOCS_QUALITY,
      omitBackground: true,
    });
    const path = `docs/screenshots/${picture.name}-${theme}.webp`;
    writeFileSync(resolve(ROOT, path), webp);
    console.log(`${path}  ${backdrop.width}x${height}  ${(webp.length / 1024).toFixed(1)} KB`);
  } finally {
    await page.close();
  }
}

export function writeSitePicture(picture: Picture, theme: Theme, cut: Cut): void {
  const path = `website/public/shots/${picture.name}-${theme}.webp`;
  writeFileSync(resolve(ROOT, path), cut.bytes);
  console.log(
    `${path}  ${cut.width}x${cut.height}  ${(cut.bytes.length / 1024).toFixed(1)} KB`,
  );
}

export function writeShotsManifest(updates: ShotManifest): void {
  if (Object.keys(updates).length === 0) return;
  const before = existsSync(SHOTS_JSON) ? readFileSync(SHOTS_JSON, "utf8") : "";
  const existing: ShotManifest = before === "" ? {} : parseShots(before);
  const after = formatShots(mergeShots(existing, updates));
  if (after === before) return;
  writeFileSync(SHOTS_JSON, after);
}

export async function writeSocial(browser: Browser): Promise<void> {
  const windowWebp = readFileSync(resolve(SITE_OUT, "window-dark.webp"));
  const font = readFileSync(FONT);
  const context = await browser.newContext({
    viewport: { width: SOCIAL_WIDTH, height: SOCIAL_HEIGHT },
    deviceScaleFactor: 1,
    colorScheme: "dark",
    reducedMotion: "reduce",
  });
  try {
    const page = await context.newPage();
    await page.setContent(socialHtml(windowWebp, font), { waitUntil: "load" });
    await page.evaluate(async () => {
      await document.fonts.load('640 88px "Mona Sans Variable"');
      await document.fonts.ready;
      await Promise.all(Array.from(document.images, (img) => img.decode()));
    });
    const png = await page.screenshot({ type: "png" });
    if (png.length >= SOCIAL_MAX_BYTES) {
      throw new Error(
        `website/public/social.png is ${(png.length / 1024).toFixed(1)} KB, over 400 KB`,
      );
    }
    writeFileSync(SOCIAL_PNG, png);
    console.log(
      `website/public/social.png  ${SOCIAL_WIDTH}x${SOCIAL_HEIGHT}  ${(png.length / 1024).toFixed(1)} KB`,
    );
  } finally {
    await context.close();
  }
}
