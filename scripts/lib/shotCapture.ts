import { chromium, type Browser, type Page } from "playwright-core";
import { SECTION_ORDER } from "../../src/lib/sections.ts";
import type { Box, Part, Picture } from "./shotPictures.ts";
import { webpSize } from "./shots.ts";

const FIXED_TIME = "2026-12-16T16:40:00+11:00";
export const SCALE = 2;
const WEBP_QUALITY = 92;
const FOLDED = JSON.stringify(
  SECTION_ORDER.filter((section) => section !== "needs_reply"),
);

export const THEMES = ["dark", "light"] as const;
export type Theme = (typeof THEMES)[number];

export interface Cut {
  readonly bytes: Buffer;
  /** In CSS points, so a double-resolution picture of 776 points is 776 wide here. */
  readonly width: number;
  readonly height: number;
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
  const box = await locator.evaluateAll((elements, first) => {
    const picked = first ? elements.slice(0, 1) : elements;
    const visible = picked
      .map((el) => el.getBoundingClientRect())
      .filter((rect) => rect.width && rect.height);
    if (visible.length === 0) return null;
    return {
      left: Math.min(...visible.map((rect) => rect.left)),
      top: Math.min(...visible.map((rect) => rect.top)),
      right: Math.max(...visible.map((rect) => rect.right)),
      bottom: Math.max(...visible.map((rect) => rect.bottom)),
    };
  }, part.first === true);
  if (box === null) throw new Error(`Nothing matches ${part.clip}`);
  const room = part.room ?? 0;
  const x = Math.round(box.left - room);
  const y = Math.round(box.top - room);
  return {
    x,
    y,
    width: Math.round(box.right - box.left + room * 2),
    height: Math.round(box.bottom - box.top + room * 2),
  };
}

function cutSize(bytes: Buffer, format: "png" | "webp") {
  if (format === "webp") {
    const pixels = webpSize(bytes);
    return { width: pixels.width / SCALE, height: pixels.height / SCALE };
  }
  return { width: bytes.readUInt32BE(16) / SCALE, height: bytes.readUInt32BE(20) / SCALE };
}

async function settledCut(page: Page, part: Part, format: "png" | "webp"): Promise<Cut> {
  const started = Date.now();
  let last: Buffer | null = null;
  while (Date.now() - started <= 10_000) {
    const clip = await clipFor(page, part);
    const bytes = await page.screenshot({
      ...(clip === undefined ? {} : { clip }),
      type: format,
      ...(format === "webp" ? { quality: WEBP_QUALITY } : {}),
    }).catch((error: unknown) => {
      if (!String(error).includes("Clipped area")) throw error;
      // A popover can be outside the window for a moment while it opens.
      return null;
    });
    if (bytes !== null && last !== null && bytes.equals(last)) {
      return { bytes, ...cutSize(bytes, format) };
    }
    if (bytes !== null) last = bytes;
    await new Promise((done) => setTimeout(done, 150));
  }
  throw new Error("The picture didn't settle within 10 seconds");
}

async function cutPart(
  browser: Browser,
  theme: Theme,
  origin: string,
  picture: Picture,
  part: Part,
): Promise<Cut> {
  const format = picture.output === "site" ? "webp" : "png";
  const context = await browser.newContext({
    colorScheme: theme,
    deviceScaleFactor: SCALE,
    reducedMotion: "reduce",
    locale: "en-AU",
    timezoneId: "Australia/Sydney",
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
      await Promise.all(
        weights.map((w) => document.fonts.load(`${w} 13px "Mona Sans"`)),
      );
      await document.fonts.ready;
    });
    return await settledCut(page, part, format);
  } finally {
    await context.close();
  }
}

export function pictureCuts(
  browser: Browser,
  theme: Theme,
  origin: string,
  picture: Picture,
): Promise<Cut[]> {
  return picture.parts.reduce<Promise<Cut[]>>(async (previous, part) => {
    const cuts = await previous;
    try {
      cuts.push(await cutPart(browser, theme, origin, picture, part));
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      throw new Error(`${picture.name} (${theme}): ${message}`);
    }
    return cuts;
  }, Promise.resolve([]));
}

/**
 * The README's overview keeps the scrollbars it had before. The website cuts
 * match the first bare pictures, taken with Playwright's hidden scrollbars.
 */
export function launchDocsBrowser(): Promise<Browser> {
  return chromium.launch({
    channel: "chrome",
    ignoreDefaultArgs: ["--hide-scrollbars"],
    args: ["--disable-gpu"],
  });
}

export function launchSiteBrowser(): Promise<Browser> {
  return chromium.launch({ channel: "chrome", args: ["--disable-gpu"] });
}
