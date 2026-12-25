// Draws the pictures of the installers into src-tauri/installer: the window of
// the macOS disk image, and the pages of the two Windows installers.
//
// Usage:
//   pnpm installer-art
//
// Run it after changing the logo, a colour or a text, and commit what it
// writes. Run directly by Node, which strips the types (see the pnpm script).

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { crc32, inflateSync } from "node:zlib";
import { Resvg } from "@resvg/resvg-js";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const OUT = resolve(ROOT, "src-tauri/installer");
const FONT = resolve(ROOT, "node_modules/@fontsource/mona-sans/files");

// The colours of the design tokens, in the notation the renderer knows.
const RAYS = ["#ff6f69", "#e9ab2b", "#61c568", "#cb86db"];
const SPECTRUM = ["#ff6f69", "#f08a4a", "#e9ab2b", "#a8bb48", "#61c568", "#58b9b0", "#6f9fe8", "#a08ae8", "#cb86db"];
const NIGHT = ["#2d2340", "#16131e", "#0c0c10"];

type Point = readonly [x: number, y: number];

interface Spot {
  x: number;
  y: number;
}

/** Where Finder puts the two icons, and how large the window is. */
const DMG: { windowSize: { width: number; height: number }; appPosition: Spot; applicationFolderPosition: Spot } =
  JSON.parse(readFileSync(resolve(ROOT, "src-tauri/tauri.conf.json"), "utf8")).bundle.macOS.dmg;

const between = (a: number, b: number, share: number) => a + (b - a) * share;

/** Light leaving `source` and falling on the line from `top` to `bottom`. */
function fan(source: Point, top: Point, bottom: Point): string {
  const at = (share: number) => `${between(top[0], bottom[0], share)} ${between(top[1], bottom[1], share)}`;
  return SPECTRUM.map((colour, i) => `<path d="M${source.join(" ")}L${at(i / SPECTRUM.length)}L${at((i + 1) / SPECTRUM.length)}Z" fill="${colour}"/>`).join("");
}

/** The four rays of the logo, spread over the same line. */
function rays(source: Point, top: Point, bottom: Point): string {
  return RAYS.map((colour, i) => {
    const share = (i + 0.5) / RAYS.length;
    return `<path d="M${source.join(" ")}L${between(top[0], bottom[0], share)} ${between(top[1], bottom[1], share)}" stroke="${colour}"/>`;
  }).join("");
}

const night = (x: number, y: number, radius: number) =>
  `<radialGradient id="night" cx="${x}" cy="${y}" r="${radius}" gradientUnits="userSpaceOnUse">${NIGHT.map((colour, i) => `<stop offset="${i / 2}" stop-color="${colour}"/>`).join("")}</radialGradient>`;

const blur = (id: string, amount: number) =>
  `<filter id="${id}" filterUnits="userSpaceOnUse" x="-100" y="-100" width="860" height="600" color-interpolation-filters="sRGB"><feGaussianBlur stdDeviation="${amount}"/></filter>`;

const fade = (id: string, from: number, to: number, stops: readonly (readonly [number, number])[]) =>
  `<linearGradient id="${id}" x1="${from}" x2="${to}" y1="0" y2="0" gradientUnits="userSpaceOnUse">${stops.map(([offset, opacity]) => `<stop offset="${offset}" stop-color="#fff" stop-opacity="${opacity}"/>`).join("")}</linearGradient>`;

const picture = (width: number, height: number, body: string) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" width="${width}" height="${height}">${body}</svg>`;

/** The window of the disk image. The app icon that Finder lays over it is the prism. */
function diskImage(): string {
  const { width, height } = DMG.windowSize;
  const { x, y } = DMG.appPosition;
  const folder = DMG.applicationFolderPosition;
  const from: Point = [x + 30, y];
  const top: Point = [folder.x - 56, folder.y - 52];
  const bottom: Point = [folder.x - 56, folder.y + 52];
  const middle = width / 2;
  const box = `x="0" y="0" width="${width}" height="${height}"`;
  // Finder writes the names in black over a picture, in dark mode too.
  const name = (icon: Spot) => `<rect x="${icon.x - 60}" y="${icon.y + 70}" width="120" height="27" rx="13.5" fill="#efedf3"/>`;
  return picture(width, height, `<defs>${night(middle, y, 400)}${blur("wide", 16)}${blur("near", 1.4)}${blur("glow", 5)}
${fade("in", 0, x - 44, [[0, 0], [1, 1]])}${fade("out", x + 52, top[0], [[0, 0.25], [0.2, 1], [0.72, 1], [1, 0]])}
<mask id="path" maskUnits="userSpaceOnUse" ${box}><rect ${box} fill="url(#out)"/></mask></defs>
<rect ${box} fill="url(#night)"/>
<rect x="0" y="${y - 4}" width="${x}" height="8" fill="url(#in)" opacity="0.5" filter="url(#glow)"/>
<rect x="0" y="${y - 1.25}" width="${x}" height="2.5" fill="url(#in)"/>
<g mask="url(#path)">
<g filter="url(#wide)" opacity="0.5">${fan(from, top, bottom)}</g>
<g filter="url(#near)" opacity="0.3">${fan(from, top, bottom)}</g>
<g stroke-width="2.25">${rays(from, top, bottom)}</g>
</g>
${name(DMG.appPosition)}${name(folder)}
<g text-anchor="middle">
<text x="${middle}" y="58" font-family="Mona Sans SemiBold" font-size="22" letter-spacing="-0.2" fill="#f4f4f7">Drag PRism into Applications</text>
<text x="${middle}" y="333" font-family="Mona Sans Medium" font-size="11.5" fill="#a0a0b0">macOS blocks the first start. Choose Done, then System Settings &gt; Privacy &amp; Security &gt; Open Anyway.</text>
</g>`);
}

// setup.exe drops pixels to make a picture smaller, which turns sharp edges
// into steps. Slightly soft ones stay smooth.
const soft = (body: string) => `<defs>${blur("soft", 0.45)}</defs><g filter="url(#soft)">${body}</g>`;

/** The left side of the first and last page on Windows, 164 wide and drawn past its edges. */
function side(height: number): string {
  const y = height / 2;
  const exit: Point = [88, y + 2];
  const top: Point = [176, y - 62];
  const bottom: Point = [176, y + 74];
  return `<defs>${night(92, y, 210)}${blur("wide", 10)}${blur("near", 1)}${blur("glow", 3.5)}${fade("in", 0, 44, [[0, 0.15], [1, 1]])}</defs>
<rect x="-10" y="-10" width="184" height="${height + 20}" fill="url(#night)"/>
<g filter="url(#wide)" opacity="0.55">${fan(exit, top, bottom)}</g>
<g filter="url(#near)" opacity="0.32">${fan(exit, top, bottom)}</g>
<g stroke-width="3.5" stroke-linecap="round">${rays(exit, top, bottom)}</g>
<rect x="-4" y="${y - 5}" width="50" height="10" fill="url(#in)" opacity="0.55" filter="url(#glow)"/>
<rect x="-4" y="${y - 1.75}" width="50" height="3.5" fill="url(#in)"/>
<path d="M70 ${y - 56}L122 ${y + 40}H18Z" fill="#fff" fill-opacity="0.05" stroke="#fff" stroke-width="6" stroke-linejoin="round"/>`;
}

/** The logo as it is on a white page, `size` wide at `x`, `y`. */
function logo(x: number, y: number, size: number): string {
  const file = readFileSync(resolve(ROOT, "docs/design/logo-light.svg"), "utf8");
  return file.replace("<svg ", `<svg x="${x}" y="${y}" width="${size}" height="${size}" `);
}

/** A WOFF file with its tables unpacked, because the renderer only reads TTF. */
function ttf(woff: Buffer): Buffer {
  const count = woff.readUInt16BE(12);
  const directory = Buffer.alloc(12 + count * 16);
  const log = Math.floor(Math.log2(count));
  woff.copy(directory, 0, 4, 8);
  [count, 2 ** log * 16, log, count * 16 - 2 ** log * 16].forEach((value, i) => directory.writeUInt16BE(value, 4 + i * 2));
  const parts = [directory];
  let offset = directory.length;
  for (let i = 0; i < count; i++) {
    const entry = 44 + i * 20;
    const [start, packed, length, checksum] = [4, 8, 12, 16].map((at) => woff.readUInt32BE(entry + at)) as [number, number, number, number];
    const raw = woff.subarray(start, start + packed);
    const table = Buffer.alloc(Math.ceil(length / 4) * 4);
    (packed < length ? inflateSync(raw) : raw).copy(table);
    woff.copy(directory, 12 + i * 16, entry, entry + 4);
    [checksum, offset, length].forEach((value, k) => directory.writeUInt32BE(value, 16 + i * 16 + k * 4));
    parts.push(table);
    offset += table.length;
  }
  return Buffer.concat(parts);
}

function chunk(type: string, data: Buffer): Buffer {
  const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
  const frame = Buffer.alloc(8);
  frame.writeUInt32BE(data.length, 0);
  frame.writeUInt32BE(crc32(body), 4);
  return Buffer.concat([frame.subarray(0, 4), body, frame.subarray(4)]);
}

/** The same PNG, saying how many pixels make up a metre, so that Finder shows it at half its size. */
function withDensity(png: Buffer, scale: number): Buffer {
  const density = Buffer.alloc(9);
  density.writeUInt32BE(Math.round((72 * scale) / 0.0254), 0);
  density.writeUInt32BE(Math.round((72 * scale) / 0.0254), 4);
  density.writeUInt8(1, 8);
  const afterHeader = 33;
  return Buffer.concat([png.subarray(0, afterHeader), chunk("pHYs", density), png.subarray(afterHeader)]);
}

/** A 24-bit bitmap, the only kind both Windows installers read. */
function bmp(pixels: Buffer, width: number, height: number): Buffer {
  const row = Math.ceil((width * 3) / 4) * 4;
  const file = Buffer.alloc(54 + row * height);
  file.write("BM", "latin1");
  file.writeUInt32LE(file.length, 2);
  file.writeUInt32LE(54, 10);
  file.writeUInt32LE(40, 14);
  file.writeInt32LE(width, 18);
  file.writeInt32LE(height, 22);
  file.writeUInt16LE(1, 26);
  file.writeUInt16LE(24, 28);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const from = (y * width + x) * 4;
      const to = 54 + (height - 1 - y) * row + x * 3;
      file[to] = pixels[from + 2] ?? 0;
      file[to + 1] = pixels[from + 1] ?? 0;
      file[to + 2] = pixels[from] ?? 0;
    }
  }
  return file;
}

const fonts = mkdtempSync(join(tmpdir(), "prism-installer-art-"));
try {
  const fontFiles = [500, 600].map((weight) => {
    const file = join(fonts, `${weight}.ttf`);
    writeFileSync(file, ttf(readFileSync(join(FONT, `mona-sans-latin-${weight}-normal.woff`))));
    return file;
  });
  const render = (svg: string, scale: number) =>
    new Resvg(svg, { fitTo: { mode: "zoom", value: scale }, background: "#ffffff", font: { fontFiles, loadSystemFonts: false } }).render();
  const save = (name: string, data: Buffer) => writeFileSync(resolve(OUT, name), data);
  const bitmap = (name: string, svg: string, scale: number) => {
    const image = render(svg, scale);
    save(name, bmp(image.pixels, image.width, image.height));
  };

  save("disk-image.png", withDensity(render(diskImage(), 2).asPng(), 2));
  // setup.exe stretches it to 191x362 at 100% and to 272x603 at 150%. This is
  // halfway between the two shapes.
  bitmap("setup-side.bmp", picture(164, 334, soft(side(334))), 2);
  // The last page of the .msi has a box in the grey of Windows, so all of it is.
  bitmap("msi-side.bmp", picture(493, 312, `<rect width="493" height="312" fill="#f0f0f0"/><svg width="164" height="312">${side(312)}</svg>`), 2);
  bitmap("msi-header.bmp", picture(493, 58, logo(443, 12, 34)), 2);
} finally {
  rmSync(fonts, { recursive: true });
}
