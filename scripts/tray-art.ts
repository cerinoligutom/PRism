// Draws the icon in the menu bar and the pictures in its menu into
// src-tauri/icons/tray.
//
// Usage:
//   pnpm artwork
//
// Run it after changing the logo, or an icon that says why a pull request needs
// you, and commit what it writes. Run directly by Node, which strips the types
// (see the pnpm script).

import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import * as lucide from "@lucide/vue";
import { Resvg } from "@resvg/resvg-js";
import { createSSRApp, h, type Component } from "vue";
import { renderToString } from "vue/server-renderer";
import { ASK_ICONS, ASK_TONE } from "../src/lib/askIcons.ts";
import { LOGO } from "../src/lib/logo.ts";
import { SECTION_INFO } from "../src/lib/sections.ts";
import { SYNC_PROBLEMS } from "../src/lib/syncProblems.ts";
import type { Tone } from "../src/lib/tones.ts";
import { icon, line, png, round } from "./lib/app-icon.ts";
import { ttf } from "./lib/font.ts";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const OUT = resolve(ROOT, "src-tauri/icons/tray");

/**
 * One colour for each tone, that shows on a light and on a dark menu: the
 * system draws the menu, and it can change its colours while PRism runs.
 */
const COLOURS = {
  talk: "#b561c8",
  review: "#288dd4",
  stop: "#e94646",
  go: "#399e43",
  warning: "#b97a10",
  danger: "#e94646",
} as const satisfies Partial<Record<Tone, string>> & Record<string, string>;

const RED = "#e5393f";

const write = (path: string, data: Buffer) => writeFileSync(resolve(OUT, path), data);

/**
 * The icon in the menu bar of macOS, 24 by 22 points at double size. macOS
 * takes only its shape and colours that itself. The light is fainter than the
 * prism, as in the logo.
 */
function glyph(): string {
  const [width, height, scale] = [48, 44, 0.7];
  const middle = (LOGO.light.x1 + LOGO.rays[0].x2) / 2;
  const place = `translate(${round(width / 2 - middle * scale)} ${round(height / 2 - 31 * scale)}) scale(${scale})`;
  const light = [LOGO.light, ...LOGO.rays].map(({ x1, y1, x2, y2 }) => line({ x1, y1, x2, y2 })).join("");
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><g transform="${place}" fill="none" stroke="#000" stroke-width="${LOGO.lineWidth}" stroke-linecap="round" stroke-linejoin="round"><g opacity="0.6">${light}</g><path d="${LOGO.prism}"/></g></svg>`;
}

/** A digit of three by five pixels. The smallest icon has no room for a curve. */
const PIXELS: Readonly<Record<string, readonly string[]>> = {
  "1": [" # ", "## ", " # ", " # ", "###"],
  "2": ["###", "  #", "###", "#  ", "###"],
  "3": ["###", "  #", "###", "  #", "###"],
  "4": ["# #", "# #", "###", "  #", "  #"],
  "5": ["###", "#  ", "###", "  #", "###"],
  "6": ["###", "#  ", "###", "# #", "###"],
  "7": ["###", "  #", " # ", " # ", " # "],
  "8": ["###", "# #", "###", "# #", "###"],
  "9": ["###", "# #", "###", "  #", "###"],
  "+": ["   ", " # ", "###", " # ", "   "],
};

function pixels(text: string, middle: number): string {
  const left = middle - (text.length * 4 - 1) / 2;
  return [...text]
    .flatMap((character, i) =>
      (PIXELS[character] ?? []).flatMap((row, y) =>
        [...row].map((dot, x) => (dot === "#" ? `<rect x="${left + i * 4 + x}" y="${middle - 2.5 + y}" width="1" height="1" fill="#fff"/>` : "")),
      ),
    )
    .join("");
}

function digits(text: string, middle: number, diameter: number): string {
  const size = diameter * (text.length > 1 ? 0.64 : 0.8);
  return `<text x="${middle}" y="${round(middle + size * 0.36)}" text-anchor="middle" font-family="Mona Sans" font-weight="700" font-size="${round(size)}" fill="#fff">${text}</text>`;
}

/** The app icon with how many pull requests have something new, in its corner. */
function numbered(size: number, count: number): string {
  if (count === 0) return icon(size, 0);
  const text = count > 9 ? "9+" : String(count);
  // An odd number of pixels, so that a digit of three stands in the middle.
  const diameter = size === 16 ? 11 : Math.round(size * 0.59);
  const middle = size - diameter / 2;
  const gap = Math.max(1, size / 24);
  const box = `width="${size}" height="${size}"`;
  return `<svg xmlns="http://www.w3.org/2000/svg" ${box}><mask id="gap" maskUnits="userSpaceOnUse" x="0" y="0" ${box}><rect ${box} fill="#fff"/><circle cx="${middle}" cy="${middle}" r="${round(diameter / 2 + gap)}" fill="#000"/></mask>
<g mask="url(#gap)">${icon(size, 0)}</g>
<circle cx="${middle}" cy="${middle}" r="${diameter / 2}" fill="${RED}"/>${size === 16 ? pixels(text, middle) : digits(text, middle, diameter)}</svg>`;
}

/**
 * The icon in the notification area of Windows and Linux, without a number,
 * with 1 to 9, and with "9+", beside each other.
 */
function strip(size: number, font: string): Buffer {
  const pictures = Array.from({ length: 11 }, (_, count) => {
    const drawn = new Resvg(numbered(size, count), { font: { fontFiles: [font], loadSystemFonts: false } }).render().asPng();
    return `<image x="${count * size}" width="${size}" height="${size}" href="data:image/png;base64,${drawn.toString("base64")}"/>`;
  });
  return png(`<svg xmlns="http://www.w3.org/2000/svg" width="${size * 11}" height="${size}">${pictures.join("")}</svg>`);
}

/** An icon of the window, in the colour it has there. */
async function sign(component: Component, colour: string, size: number): Promise<Buffer> {
  const svg = await renderToString(createSSRApp({ render: () => h(component, { color: colour, size }) }));
  return png(svg.replace(/<!--.*?-->/g, ""));
}

const component = (name: string): Component => {
  const exported = name.replace(/(?:^|-)([a-z])/g, (_, letter: string) => letter.toUpperCase());
  const found = (lucide as unknown as Readonly<Record<string, Component | undefined>>)[exported];
  if (found === undefined) throw new Error(`Lucide has no icon ${exported}`);
  return found;
};

mkdirSync(resolve(OUT, "small"), { recursive: true });

write("menu-bar.png", png(glyph()));

const temporary = mkdtempSync(join(tmpdir(), "prism-font-"));
const font = join(temporary, "bold.ttf");
writeFileSync(font, ttf(readFileSync(resolve(ROOT, "node_modules/@fontsource/mona-sans/files/mona-sans-latin-700-normal.woff"))));
// Windows takes 16 to 48 pixels, depending on the size of its text. Linux sends
// every size, so a panel can pick the one that fits.
for (const size of [16, 20, 22, 24, 32, 48, 64]) write(`numbers-${size}.png`, strip(size, font));
rmSync(temporary, { recursive: true });

// macOS and Linux scale the icons of a menu, and Windows doesn't.
const signs = new Map<string, readonly [Component, string]>();
for (const [kind, name] of Object.entries(ASK_ICONS)) {
  signs.set(name, [component(name), COLOURS[ASK_TONE[kind as keyof typeof ASK_TONE] as keyof typeof COLOURS]]);
}
for (const [problem, { icon: shown, tone, word }] of Object.entries(SYNC_PROBLEMS)) {
  if (word !== null) signs.set(problem.replaceAll("_", "-"), [shown, COLOURS[tone as keyof typeof COLOURS]]);
}
// The other sections have one of the icons above, see `SectionIcon.vue`.
signs.set("message-square-reply", [component("message-square-reply"), COLOURS[SECTION_INFO.needs_reply.tone as keyof typeof COLOURS]]);
for (const [name, [shown, colour]] of signs) {
  write(`${name}.png`, await sign(shown, colour, 36));
  write(`small/${name}.png`, await sign(shown, colour, 16));
}
