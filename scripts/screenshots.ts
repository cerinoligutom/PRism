// Takes pictures of every feature into docs/screenshots, in dark and light. The
// README shows `overview`. The pictures `menu` and `notification` in that folder
// aren't in the list below, because they show the real app on macOS.
//
// Usage:
//   pnpm screenshots              # all pictures
//   pnpm screenshots asks stats   # only the named ones
//
// Run it after changing what the pictures show, and commit what it writes. Run
// directly by Node, which strips the types (see the pnpm script).

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, type Browser, type Page } from "playwright-core";
import { createServer } from "vite";
import { SECTION_ORDER } from "../src/lib/sections.ts";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const OUT = resolve(ROOT, "docs/screenshots");
const FIXED_TIME = "2026-12-16T16:40:00+11:00";
const SCALE = 2;
const THEMES = ["dark", "light"] as const;
type Theme = (typeof THEMES)[number];

interface Box {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

interface Part {
  readonly path: string;
  /** What to cut out: all elements a selector finds, or a box. The whole window without it. */
  readonly clip?: string | Box;
  /** Space of the page around those elements. -1 leaves out a border of their own. */
  readonly room?: number;
  readonly steps?: (page: Page) => Promise<void>;
  /** Folds every section but the first, so that all of them fit. */
  readonly fold?: boolean;
}

interface Picture {
  readonly name: string;
  readonly width: number;
  readonly height: number;
  readonly backdrop?: { readonly width: number; readonly room: number };
  readonly parts: readonly Part[];
}

interface Cut {
  readonly png: Buffer;
  readonly width: number;
  readonly height: number;
}

const FOLDED = JSON.stringify(SECTION_ORDER.filter((section) => section !== "needs_reply"));

const PICTURES: readonly Picture[] = [
  { name: "overview", width: 1280, height: 800, backdrop: { width: 1360, room: 40 },
    parts: [{ path: "/?pr=1:PR_kwDO_mock_482" }] },
  { name: "asks", width: 1048, height: 700,
    parts: [{ path: "/list/all?q=is:new", clip: "article.row" }] },
  { name: "sections", width: 1048, height: 800, parts: [{ path: "/", clip: "main", fold: true }] },
  { name: "conversation", width: 1440, height: 3200,
    parts: [{ path: "/?pr=1:PR_kwDO_mock_482", clip: "[data-ask-key]" }] },
  { name: "signals", width: 1440, height: 3200,
    parts: [{ path: "/?pr=1:PR_kwDO_mock_482", clip: ".identity, .stats", room: 16 }] },
  { name: "stats", width: 1048, height: 784, parts: [{ path: "/stats", clip: "main",
    steps: (page) => page.getByRole("radio", { name: "12 months" }).click() }] },
  { name: "search", width: 1048, height: 470,
    parts: [{ path: "/list/authored?group=repository&q=is:failing", clip: "main" }] },
  { name: "activity", width: 1048, height: 594, parts: [{ path: "/activity", clip: "main" }] },
  { name: "guide", width: 1048, height: 800, parts: [{ path: "/guide", clip: "#row", room: 16 }] },
  { name: "yours", width: 1048, height: 700, backdrop: { width: 880, room: 20 },
    parts: [
      { path: "/", clip: ".prism-popover__content", room: -1,
        steps: (page) => page.getByRole("button", { name: "View options" }).click() },
      { path: "/settings/appearance", clip: ".options", room: -1 }] },
  { name: "keyboard", width: 1048, height: 700, backdrop: { width: 480, room: 20 },
    parts: [{ path: "/", clip: '[role="dialog"]', room: -1,
      steps: (page) => page.keyboard.press("?") }] },
  { name: "accounts", width: 1048, height: 700, backdrop: { width: 480, room: 20 },
    parts: [{ path: "/?demo=two-accounts", clip: { x: 0, y: 0, width: 440, height: 530 },
      steps: (page) => page.getByRole("combobox", { name: "Account" }).click() }] },
  { name: "access", width: 1048, height: 700, parts: [{ path: "/settings/accounts",
    clip: 'section.group:has-text("What PRism can access")', room: 20 }] },
];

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

function pickPictures(args: readonly string[]): readonly Picture[] {
  if (args.length === 0) return PICTURES;
  const unknown = args.filter((arg) => !PICTURES.some((p) => p.name === arg));
  if (unknown.length === 0) return PICTURES.filter((p) => args.includes(p.name));
  const known = PICTURES.map((p) => p.name).join(", ");
  throw new Error(`Unknown picture: ${unknown.join(", ")}. Known names: ${known}`);
}

function foldedStorage(origin: string) {
  const localStorage = [{ name: "prism:inbox:folded", value: FOLDED }];
  return { cookies: [], origins: [{ origin, localStorage }] };
}

async function clipFor(page: Page, part: Part): Promise<Box | undefined> {
  if (part.clip === undefined) return undefined;
  if (typeof part.clip !== "string") return part.clip;
  const locator = page.locator(part.clip);
  await locator.first().waitFor({ state: "visible", timeout: 10_000 });
  const box = await locator.evaluateAll((elements) => {
    const visible = elements
      .map((el) => el.getBoundingClientRect())
      .filter((rect) => rect.width && rect.height);
    if (visible.length === 0) return null;
    return {
      left: Math.min(...visible.map((r) => r.left)), top: Math.min(...visible.map((r) => r.top)),
      right: Math.max(...visible.map((r) => r.right)), bottom: Math.max(...visible.map((r) => r.bottom)),
    };
  });
  if (box === null) throw new Error(`Nothing matches ${part.clip}`);
  const room = part.room ?? 0;
  const x = Math.round(box.left - room);
  const y = Math.round(box.top - room);
  return { x, y, width: Math.round(box.right + room) - x, height: Math.round(box.bottom + room) - y };
}

async function settledCut(page: Page, part: Part): Promise<Cut> {
  const started = Date.now();
  let last: Buffer | null = null;
  while (Date.now() - started <= 10_000) {
    const clip = await clipFor(page, part);
    const png = await page.screenshot({ clip, type: "png" }).catch((error: unknown) => {
      if (!String(error).includes("Clipped area")) throw error;
      // A popover can be outside the window for a moment while it opens.
      return null;
    });
    if (png !== null && last !== null && png.equals(last)) {
      // The PNG's width and height: Playwright cuts a clip down to the window.
      return { png, width: png.readUInt32BE(16) / SCALE, height: png.readUInt32BE(20) / SCALE };
    }
    if (png !== null) last = png;
    await new Promise((done) => setTimeout(done, 150));
  }
  throw new Error("The picture didn't settle within 10 seconds");
}

async function cutPart(
  browser: Browser, theme: Theme, origin: string, picture: Picture, part: Part,
): Promise<Cut> {
  const context = await browser.newContext({
    colorScheme: theme, deviceScaleFactor: SCALE,
    reducedMotion: "reduce", locale: "en-AU", timezoneId: "Australia/Sydney",
    viewport: { width: picture.width, height: picture.height },
    storageState: part.fold === true ? foldedStorage(origin) : undefined,
  });
  try {
    const page = await context.newPage();
    await page.clock.setFixedTime(new Date(FIXED_TIME));
    await page.goto(new URL(part.path, origin).href, { waitUntil: "load" });
    await page.locator(".shell").waitFor({ state: "visible" });
    if (part.steps !== undefined) await part.steps(page);
    await page.evaluate(async () => {
      const weights = [400, 500, 600, 700];
      await Promise.all(weights.map((w) => document.fonts.load(`${w} 13px "Mona Sans"`)));
      await document.fonts.ready;
    });
    return await settledCut(page, part);
  } finally {
    await context.close();
  }
}

async function compose(theme: Theme, browser: Browser, pic: Picture, cuts: readonly Cut[]): Promise<void> {
  const backdrop = pic.backdrop ?? { width: 880, room: 28 };
  const height = Math.max(...cuts.map((cut) => cut.height)) + backdrop.room * 2;
  const images = cuts.map((cut) => {
    const src = `data:image/png;base64,${cut.png.toString("base64")}`;
    return `<img src="${src}" width="${cut.width}" height="${cut.height}">`;
  }).join("");
  const { background, shadow } = BACKDROPS[theme];
  const css = `${BASE_CSS}
.backdrop { width: ${backdrop.width}px; padding: ${backdrop.room}px; background: ${background}; }
.backdrop img { box-shadow: ${shadow}; }`;
  const page = await browser.newPage({
    colorScheme: theme, deviceScaleFactor: SCALE, viewport: { width: backdrop.width, height },
  });
  try {
    const html = `<!doctype html><style>${css}</style><div class="backdrop">${images}</div>`;
    await page.setContent(html, { waitUntil: "load" });
    await page.evaluate(() => Promise.all(Array.from(document.images, (img) => img.decode())));
    const webp = await page.locator(".backdrop").screenshot({
      type: "webp", quality: 90, omitBackground: true });
    const path = `docs/screenshots/${pic.name}-${theme}.webp`;
    writeFileSync(resolve(ROOT, path), webp);
    console.log(`${path}  ${backdrop.width}x${height}  ${(webp.length / 1024).toFixed(1)} KB`);
  } finally {
    await page.close();
  }
}

async function main(): Promise<void> {
  const pictures = pickPictures(process.argv.slice(2));
  mkdirSync(OUT, { recursive: true });
  const server = await createServer({
    configFile: resolve(ROOT, "vite.config.ts"), logLevel: "error",
    server: { host: "127.0.0.1", port: 0, strictPort: false },
  });
  let browser: Browser | null = null;
  try {
    await server.listen();
    const baseUrl = server.resolvedUrls?.local[0];
    if (baseUrl === undefined) throw new Error("Vite didn't give a local address");
    const origin = new URL(baseUrl).origin;
    const launched = await chromium.launch({
      channel: "chrome", ignoreDefaultArgs: ["--hide-scrollbars"],
      // GPU rasterisation can anti-alias the same edge differently between runs.
      args: ["--disable-gpu"],
    });
    browser = launched;
    await Promise.all(THEMES.map(async (theme) => {
      for (const picture of pictures) {
        try {
          const cuts: Cut[] = [];
          for (const part of picture.parts) cuts.push(await cutPart(launched, theme, origin, picture, part));
          await compose(theme, launched, picture, cuts);
        } catch (error) {
          const message = error instanceof Error ? error.message : String(error);
          throw new Error(`${picture.name} (${theme}): ${message}`);
        }
      }
    }));
  } finally {
    await browser?.close();
    await server.close();
  }
}

main().catch((error: unknown) => {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
});
