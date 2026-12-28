import { LOGO } from "../../src/lib/logo.ts";

export const SOCIAL_WIDTH = 1200;
export const SOCIAL_HEIGHT = 630;

function logoSvg(): string {
  const rays = LOGO.rays
    .map(
      (ray) =>
        `<line x1="${ray.x1}" y1="${ray.y1}" x2="${ray.x2}" y2="${ray.y2}" stroke="${ray.stroke}"/>`,
    )
    .join("");
  return (
    `<svg class="logo" viewBox="0 0 64 64" fill="none" stroke-width="${LOGO.lineWidth}" ` +
    `stroke-linecap="round" stroke-linejoin="round">` +
    `<line x1="${LOGO.light.x1}" y1="${LOGO.light.y1}" x2="${LOGO.light.x2}" y2="${LOGO.light.y2}" ` +
    `stroke="currentColor" opacity="0.55"/>${rays}<path d="${LOGO.prism}" stroke="currentColor"/>` +
    `</svg>`
  );
}

/** The dark 1200 by 630 card that GitHub and other sites show for a link. */
export function socialHtml(windowWebp: Buffer, fontWoff2: Buffer): string {
  const font = `data:font/woff2;base64,${fontWoff2.toString("base64")}`;
  const picture = `data:image/webp;base64,${windowWebp.toString("base64")}`;
  return `<!doctype html>
<html lang="en-AU">
<head>
<meta charset="utf-8">
<style>
@font-face {
  font-family: "Mona Sans Variable";
  src: url("${font}") format("woff2-variations");
  font-weight: 200 900;
  font-style: normal;
}
*, *::before, *::after { box-sizing: border-box; }
html, body { margin: 0; padding: 0; background: #0c0c10; }
body {
  width: ${SOCIAL_WIDTH}px;
  height: ${SOCIAL_HEIGHT}px;
  overflow: hidden;
  font-family: "Mona Sans Variable", sans-serif;
}
.card {
  position: relative;
  width: ${SOCIAL_WIDTH}px;
  height: ${SOCIAL_HEIGHT}px;
  overflow: hidden;
  background: #0c0c10;
  color: #f4f4f7;
}
.copy { position: absolute; left: 72px; top: 88px; }
.logo { display: block; width: 64px; height: 64px; color: #f4f4f7; }
h1 {
  margin: 56px 0 0 -.045em;
  font-size: 88px;
  line-height: .94;
  letter-spacing: -.04em;
  font-weight: 640;
  color: #f4f4f7;
}
.shot {
  position: absolute;
  left: 660px;
  top: 200px;
  display: block;
  width: 1020px;
  height: auto;
  border-radius: 14px;
  border: 1px solid #3d3d49;
  box-shadow: 0 24px 70px rgb(0 0 0 / .6);
}
</style>
</head>
<body>
<div class="card">
  <div class="copy">
    ${logoSvg()}
    <h1>See where<br>you're needed.</h1>
  </div>
  <img class="shot" alt="" src="${picture}">
</div>
</body>
</html>`;
}
