import { readFileSync } from "node:fs";
import { fileURLToPath, URL } from "node:url";
import { defineConfig } from "vitepress";
import { withComponentTexts } from "./searchText.ts";
import { systemTheme } from "./systemTheme.ts";

/** Where the site will be, from actions/configure-pages. Without it, as in development, it's at the root. */
const address = new URL(process.env.WEBSITE_URL ?? "http://localhost:4173");
const base = address.pathname.endsWith("/") ? address.pathname : `${address.pathname}/`;
const site = new URL(base, address).href;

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
  markdown: { headers: { level: [2, 3] } },
  themeConfig: {
    search: {
      provider: "local",
      options: {
        _render: (source, env, md) => md.renderAsync(withComponentTexts(source), env),
      },
    },
  },
  sitemap: { hostname: site },
  head: [
    ["link", { rel: "icon", type: "image/svg+xml", href: `${base}icon.svg` }],
    ["meta", { name: "color-scheme", content: "light dark" }],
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
  vite: {
    resolve: { alias: { "@": fileURLToPath(new URL("../../src", import.meta.url)) } },
    css: { postcss: { plugins: [systemTheme()] } },
  },
});
