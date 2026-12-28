import { readFileSync } from "node:fs";
import { fileURLToPath, URL } from "node:url";
import { defineConfig } from "vitepress";
import { pxToRem } from "../../scripts/lib/pxToRem.ts";
import { searchText } from "./searchText.ts";
import { systemTheme } from "./systemTheme.ts";

/** Where the site will be, from actions/configure-pages. Without it, as in development, it's at the root. */
const address = new URL(process.env.WEBSITE_URL ?? "http://localhost:4173");
const base = address.pathname.endsWith("/") ? address.pathname : `${address.pathname}/`;
const site = new URL(base, address).href;

const app = fileURLToPath(new URL("../../src", import.meta.url));

const description =
  "PRism is a desktop app that shows which GitHub pull requests need you, why, and where. Free, open source, for macOS, Windows and Linux.";

/** Runs before the first paint, so nothing on the page changes once it's there. */
const setup = readFileSync(new URL("./setup.js", import.meta.url), "utf8").trim();

export default defineConfig({
  lang: "en-AU",
  title: "PRism",
  titleTemplate: ":title - PRism",
  description,
  base,
  cleanUrls: true,
  appearance: false,
  markdown: {
    headers: { level: [2, 3] },
    config(md) {
      // The button only has an icon, and a title would bring the browser's own tooltip. The
      // language, such as "bash", tells nobody anything, and covers the code on a phone.
      const { fence } = md.renderer.rules;
      if (fence === undefined || fence === null) throw new Error("VitePress has no rule for code");
      md.renderer.rules.fence = (...args) =>
        fence(...args)
          .replace('title="Copy code"', 'aria-label="Copy the code"')
          .replace(/<span class="lang">[^<]*<\/span>/, "");
      // A wide table scrolls in a box of its own, with the arrow keys too.
      md.renderer.rules.table_open = () => '<div class="table" tabindex="0"><table>';
      md.renderer.rules.table_close = () => "</table></div>";
    },
  },
  themeConfig: {
    search: {
      provider: "local",
      options: {
        _render: (source, env, md) => md.renderAsync(searchText(source), env),
      },
    },
  },
  sitemap: { hostname: site },
  head: [
    ["link", { rel: "icon", type: "image/svg+xml", href: `${base}icon.svg` }],
    ["meta", { name: "color-scheme", content: "dark light" }],
    // The text also follows the size set in the system, where the browser knows this.
    ["meta", { name: "text-scale", content: "scale" }],
    ["script", {}, setup],
  ],
  transformHead({ pageData, title, description: summary }) {
    if (pageData.isNotFound) return [];
    const path = pageData.relativePath.replace(/(^|\/)index\.md$/, "$1").replace(/\.md$/, "");
    const url = new URL(path, site).href;
    return [
      ["link", { rel: "canonical", href: url }],
      ["meta", { property: "og:type", content: "website" }],
      ["meta", { property: "og:site_name", content: "PRism" }],
      ["meta", { property: "og:title", content: title }],
      ["meta", { property: "og:description", content: summary }],
      ["meta", { property: "og:url", content: url }],
      ["meta", { property: "og:image", content: new URL("social.png", site).href }],
      ["meta", { name: "twitter:card", content: "summary_large_image" }],
    ];
  },
  transformHtml(html, _file, { page, content }) {
    // VitePress leaves the page for unknown addresses empty until its script runs.
    if (page !== "404.md") return;
    return html.replace('<div id="app"></div>', () => `<div id="app">${content}</div>`);
  },
  vite: {
    resolve: { alias: { "@": app } },
    // The app's styles count on its build to turn px into rem. The website's own say rem for
    // what grows with the text.
    css: { postcss: { plugins: [pxToRem({ within: app }), systemTheme()] } },
  },
});
