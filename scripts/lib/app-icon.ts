// Draws the app icon and the logo, for the scripts that write them into files.

import { Resvg } from "@resvg/resvg-js";
import { LOGO } from "../../src/lib/logo.ts";

export const line = (attributes: Readonly<Record<string, string | number>>) =>
  `<line ${Object.entries(attributes).map(([name, value]) => `${name}="${value}"`).join(" ")}/>`;

export const picture = (size: number, body: string) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size} ${size}">${body}</svg>\n`;

const gradient = (id: string, from: string, to: string) =>
  `<linearGradient id="${id}" x2="0" y2="1"><stop ${from}/><stop offset="1" ${to}/></linearGradient>`;

export const round = (value: number) => Math.round(value * 1000) / 1000;

export function logo(ink: string, lineWidth: number = LOGO.lineWidth, light = true): string {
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
export function icon(size: number, margin: number): string {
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

export const png = (svg: string) => new Resvg(svg).render().asPng();
