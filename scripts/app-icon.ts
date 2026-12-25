// Draws the logo where PRism's window doesn't: the app icons of the three
// systems, the icon of the browser tab in development, and the logo by itself.
//
// Usage:
//   pnpm artwork
//
// Run it after changing the logo, and commit what it writes. Run directly by
// Node, which strips the types (see the pnpm script).

import { writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Resvg } from "@resvg/resvg-js";
import { LOGO } from "../src/lib/logo.ts";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");

const line = (attributes: Readonly<Record<string, string | number>>) =>
  `<line ${Object.entries(attributes).map(([name, value]) => `${name}="${value}"`).join(" ")}/>`;

const picture = (size: number, body: string) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size} ${size}">${body}</svg>\n`;

const gradient = (id: string, from: string, to: string) =>
  `<linearGradient id="${id}" x2="0" y2="1"><stop ${from}/><stop offset="1" ${to}/></linearGradient>`;

const round = (value: number) => Math.round(value * 1000) / 1000;

function logo(ink: string, lineWidth: number = LOGO.lineWidth, light = true): string {
  return `<g fill="none" stroke-width="${round(lineWidth)}" stroke-linecap="round" stroke-linejoin="round">
${light ? line({ ...LOGO.light, stroke: ink, opacity: 0.55 }) : ""}
${LOGO.rays.map(line).join("\n")}
<path d="${LOGO.prism}" stroke="${ink}"/>
</g>`;
}

/**
 * The app icon: the logo on a dark tile, with `margin` pixels free around it.
 *
 * Lines that look right in the Dock vanish in a title bar. So the smaller the
 * tile, the heavier the lines and the more of it the logo fills. The smallest
 * leave out the light that comes in.
 */
function icon(size: number, margin: number): string {
  const tile = size - 2 * margin;
  const light = tile >= 22;
  const lineWidth = LOGO.lineWidth * (1 + 7 / tile);
  // The logo reaches from 3, or from 9 without its light, to 60, and from 13 down to 49.
  const left = (light ? 3 : 9) - lineWidth / 2;
  const right = 60 + lineWidth / 2;
  const scale = (tile * 0.76 + 2.2) / (right - left);
  const x = size / 2 - ((left + right) / 2) * scale;
  // A little above the middle, because a triangle is heavy at its foot. The
  // foot ends on a whole pixel, which keeps it sharp.
  const foot = (49 + lineWidth / 2) * scale;
  const y = Math.round(size / 2 - 31 * scale - tile * 0.012 + foot) - foot;
  const rim = Math.max(1, tile * 0.008);
  const box = (inset: number) =>
    `x="${round(margin + inset)}" y="${round(margin + inset)}" width="${round(tile - 2 * inset)}" height="${round(tile - 2 * inset)}" rx="${round(tile * 0.226 - inset)}"`;
  return picture(size, `<defs>${gradient("tile", 'stop-color="#2b2438"', 'stop-color="#0e0c13"')}${gradient("rim", 'stop-color="#fff" stop-opacity="0.2"', 'stop-color="#fff" stop-opacity="0.08"')}</defs>
<rect ${box(0)} fill="url(#tile)"/>
<rect ${box(rim / 2)} fill="none" stroke="url(#rim)" stroke-width="${round(rim)}"/>
<g transform="translate(${round(x)} ${round(y)}) scale(${round(scale)})">${logo("#fff", lineWidth, light)}</g>`);
}

const png = (svg: string) => new Resvg(svg).render().asPng();

/** The Windows icon, in every size Windows asks for. The small ones have no room to leave free. */
function ico(): Buffer {
  const sizes = [16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256];
  const images = sizes.map((size) => png(icon(size, size < 40 ? 0 : Math.round(size / 24))));
  const directory = Buffer.alloc(6 + 16 * sizes.length);
  directory.writeUInt16LE(1, 2);
  directory.writeUInt16LE(sizes.length, 4);
  let offset = directory.length;
  sizes.forEach((size, i) => {
    const entry = 6 + 16 * i;
    const length = images[i]?.length ?? 0;
    // One byte each, in which 256 is written as 0.
    directory.writeUInt8(size % 256, entry);
    directory.writeUInt8(size % 256, entry + 1);
    directory.writeUInt16LE(1, entry + 4);
    directory.writeUInt16LE(32, entry + 6);
    directory.writeUInt32LE(length, entry + 8);
    directory.writeUInt32LE(offset, entry + 12);
    offset += length;
  });
  return Buffer.concat([directory, ...images]);
}

function chunk(type: string, data: Buffer): Buffer {
  const head = Buffer.alloc(8);
  head.write(type, "latin1");
  head.writeUInt32BE(data.length + 8, 4);
  return Buffer.concat([head, data]);
}

/**
 * The macOS icon, with the margin of Apple's own apps. The pictures for 16 and
 * 32 points on a screen without Retina are left out: macOS 27 puts a grey plate
 * behind those two, and none when it makes them from the larger ones.
 */
function icns(): Buffer {
  const sizes = { ic11: 32, ic12: 64, ic07: 128, ic13: 256, ic08: 256, ic14: 512, ic09: 512, ic10: 1024 };
  return chunk("icns", Buffer.concat(Object.entries(sizes).map(([type, size]) => chunk(type, png(icon(size, Math.round((size * 100) / 1024)))))));
}

const write = (path: string, data: string | Buffer) => writeFileSync(resolve(ROOT, path), data);

write("src-tauri/icons/icon.icns", icns());
write("src-tauri/icons/icon.ico", ico());
// For Linux, as large as Ubuntu's own square icons. Its dock takes 48 and its app
// grid 64. Only the .deb and the .rpm have those two, through their "files" in
// tauri.conf.json: an AppImage would take one of them as its own picture, which
// is what file managers show, and not the sharper 128.
for (const [name, size] of [["32x32", 32], ["48x48", 48], ["64x64", 64], ["128x128", 128], ["128x128@2x", 256], ["icon", 512]] as const) {
  write(`src-tauri/icons/${name}.png`, png(icon(size, size / 16)));
}
write("src/assets/icon.svg", icon(32, 0));
// By itself, for a light and a dark background: the README shows the SVG, and the
// PNG is for places that don't take an SVG.
for (const [theme, ink] of [["light", "#1f2328"], ["dark", "#e6edf3"]] as const) {
  write(`docs/design/logo-${theme}.svg`, picture(64, logo(ink)));
  write(`docs/design/logo-${theme}.png`, png(picture(1024, `<g transform="scale(16)">${logo(ink)}</g>`)));
}
