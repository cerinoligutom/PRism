// Checks the built website: every page, link, anchor and resource it names, and that
// the text size set in the browser counts.

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { DOCS } from "../../website/.vitepress/pages.ts";
import {
  cssUrls,
  normalizeBase,
  parseSrcset,
  resolveLink,
  resolveLocalPath,
  resolveResource,
} from "./site-links.ts";
import { JSDOM } from "jsdom";
import postcss from "postcss";

export interface SiteProblem {
  readonly page: string;
  readonly address?: string;
  readonly problem: string;
}

export function formatProblem(problem: SiteProblem): string {
  if (problem.address === undefined) return `${problem.page}: ${problem.problem}`;
  return `${problem.page}: ${problem.address}: ${problem.problem}`;
}

export interface CheckSiteOptions {
  readonly base?: string;
  readonly docs?: readonly { readonly path: string }[];
}

/** The root and nothing inside it, such as `html` or `:root[data-theme="light"]`. */
const ROOT_SELECTOR = /^(?:html|:root)(?![\w-])[^\s>+~]*$/;

interface CheckContext {
  readonly folder: string;
  readonly base: string;
  readonly htmlFiles: ReadonlySet<string>;
  readonly report: (problem: SiteProblem) => void;
  readonly documents: Map<string, Document>;
  readonly ids: Map<string, ReadonlySet<string>>;
  readonly css: Map<string, readonly string[]>;
  readonly checkedCss: Set<string>;
}

function listFiles(folder: string, suffix: string): string[] {
  const found: string[] = [];
  const walk = (directory: string, prefix: string): void => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const rel = prefix === "" ? entry.name : `${prefix}/${entry.name}`;
      if (entry.isDirectory()) {
        if (rel === "try") continue;
        walk(join(directory, entry.name), rel);
      } else if (entry.isFile() && entry.name.endsWith(suffix)) {
        found.push(rel);
      }
    }
  };
  walk(folder, "");
  return found.sort();
}

function pathOf(folder: string, rel: string): string {
  return join(folder, ...rel.split("/"));
}

function existsInFolder(folder: string, rel: string): boolean {
  return rel !== "" && existsSync(pathOf(folder, rel));
}

function documentOf(context: CheckContext, rel: string): Document {
  const cached = context.documents.get(rel);
  if (cached !== undefined) return cached;
  const html = readFileSync(pathOf(context.folder, rel), "utf8");
  const document = new JSDOM(html).window.document;
  context.documents.set(rel, document);
  return document;
}

function idsOf(context: CheckContext, rel: string): ReadonlySet<string> {
  const cached = context.ids.get(rel);
  if (cached !== undefined) return cached;
  const ids = new Set<string>();
  for (const element of documentOf(context, rel).querySelectorAll("[id]")) {
    const id = element.getAttribute("id") ?? "";
    if (id !== "") ids.add(id);
  }
  context.ids.set(rel, ids);
  return ids;
}

export function checkSite(folder: string, options: CheckSiteOptions = {}): SiteProblem[] {
  const base = normalizeBase(options.base ?? "/");
  const docs = options.docs ?? DOCS.flatMap((group) => group.pages);
  const htmlFiles = listFiles(folder, ".html");
  const problems: SiteProblem[] = [];
  const seen = new Set<string>();
  const context: CheckContext = {
    folder,
    base,
    htmlFiles: new Set(htmlFiles),
    report(problem) {
      const line = formatProblem(problem);
      if (seen.has(line)) return;
      seen.add(line);
      problems.push(problem);
    },
    documents: new Map(),
    ids: new Map(),
    css: new Map(),
    checkedCss: new Set(),
  };
  for (const rel of htmlFiles) {
    const document = documentOf(context, rel);
    checkContent(context, rel, document);
    checkLinks(context, rel, document);
    checkResources(context, rel, document);
  }
  checkDocs(context, docs);
  checkTry(context);
  checkUnlinkedCss(context);
  checkTextSize(context);
  return problems;
}

function checkContent(context: CheckContext, rel: string, document: Document): void {
  const headings = document.querySelectorAll("h1");
  if (headings.length === 0) context.report({ page: rel, problem: "has no <h1>" });
  if (headings.length > 1) {
    context.report({ page: rel, problem: `has ${headings.length} <h1> elements` });
  }
  const title = document.querySelector("title")?.textContent?.trim() ?? "";
  if (title === "") context.report({ page: rel, problem: "has no <title>" });
  const description = [...document.querySelectorAll("meta")].find(
    (meta) => (meta.getAttribute("name") ?? "").toLowerCase() === "description",
  );
  if ((description?.getAttribute("content") ?? "").trim() === "") {
    context.report({ page: rel, problem: "has no description" });
  }
  for (const image of document.querySelectorAll("img")) {
    if (!image.hasAttribute("alt")) {
      const src = image.getAttribute("src") ?? "";
      context.report({ page: rel, address: src === "" ? "(no src)" : src, problem: "<img> has no alt" });
    }
    if (!image.hasAttribute("src") && !image.hasAttribute("srcset")) {
      context.report({ page: rel, address: "(no src)", problem: "<img> has no src" });
    }
  }
}

function checkLinks(context: CheckContext, rel: string, document: Document): void {
  for (const link of document.querySelectorAll("a[href]")) {
    const address = link.getAttribute("href") ?? "";
    const target = resolveLink(address, rel, context.base);
    if (target === null) continue;
    if (target.kind === "leaves") {
      context.report({
        page: rel,
        address,
        problem: `link leaves the website, whose addresses start with "${context.base}"`,
      });
      continue;
    }
    if (!existsInFolder(context.folder, target.path)) {
      context.report({
        page: rel,
        address,
        problem: `link doesn't lead to a file (looked for "${target.path}")`,
      });
      continue;
    }
    if (
      target.fragment !== "" &&
      target.path.endsWith(".html") &&
      !idsOf(context, target.path).has(target.fragment)
    ) {
      context.report({
        page: rel,
        address,
        problem: `link has no id "${target.fragment}" on "${target.path}"`,
      });
    }
  }
}

function checkResources(context: CheckContext, rel: string, document: Document): void {
  for (const element of document.querySelectorAll("[src]")) {
    const address = element.getAttribute("src") ?? "";
    inspectResource(context, rel, rel, address, resourceKind(element));
  }
  for (const element of document.querySelectorAll("[srcset]")) {
    const srcset = element.getAttribute("srcset") ?? "";
    for (const address of parseSrcset(srcset)) {
      inspectResource(context, rel, rel, address, `${resourceKind(element)} in srcset`);
    }
  }
  for (const link of document.querySelectorAll("link[href]")) {
    const tokens = (link.getAttribute("rel") ?? "").toLowerCase().split(/\s+/);
    if (tokens.includes("canonical")) continue;
    const address = link.getAttribute("href") ?? "";
    const stylesheet = tokens.includes("stylesheet") || pathOnly(address).endsWith(".css");
    inspectResource(context, rel, rel, address, stylesheet ? "stylesheet" : "link");
    if (stylesheet) checkStylesheet(context, rel, address);
  }
}

function resourceKind(element: Element): string {
  const tag = element.tagName.toLowerCase();
  if (tag === "img" || tag === "source") return "picture";
  if (tag === "script") return "script";
  if (tag === "iframe" || tag === "frame") return "frame";
  return tag === "link" ? "link" : tag;
}

function pathOnly(address: string): string {
  return address.split(/[?#]/, 1)[0] ?? "";
}

function inspectResource(
  context: CheckContext,
  page: string,
  fromPath: string,
  address: string,
  kind: string,
  source?: string,
): void {
  const target = resolveResource(address, fromPath, context.base);
  const where = source === undefined ? "" : ` in ${source}`;
  const shown = address.trim() === "" ? "(empty)" : address;
  if (target.kind === "inline") return;
  if (target.kind === "empty") {
    context.report({ page, address: shown, problem: `${kind}${where} has no address` });
    return;
  }
  if (target.kind === "remote") {
    context.report({ page, address: shown, problem: `${kind}${where} comes from another server` });
    return;
  }
  if (target.kind === "leaves") {
    context.report({
      page,
      address: shown,
      problem: `${kind}${where} leaves the website, whose addresses start with "${context.base}"`,
    });
    return;
  }
  if (!existsInFolder(context.folder, target.path)) {
    context.report({
      page,
      address: shown,
      problem: `${kind}${where} doesn't exist (looked for "${target.path}")`,
    });
  }
}

function checkStylesheet(context: CheckContext, page: string, address: string): void {
  const target = resolveResource(address, page, context.base);
  if (target.kind !== "local" || !target.path.endsWith(".css")) return;
  if (!existsInFolder(context.folder, target.path)) return;
  checkCssFile(context, page, target.path);
}

function cssUrlsOf(context: CheckContext, rel: string): readonly string[] {
  const cached = context.css.get(rel);
  if (cached !== undefined) return cached;
  const urls = cssUrls(readFileSync(pathOf(context.folder, rel), "utf8"));
  context.css.set(rel, urls);
  return urls;
}

function checkCssFile(context: CheckContext, page: string, rel: string): void {
  context.checkedCss.add(rel);
  for (const address of cssUrlsOf(context, rel)) {
    inspectResource(context, page, rel, address, "url(...)", `stylesheet "${rel}"`);
  }
}

function checkUnlinkedCss(context: CheckContext): void {
  for (const rel of listFiles(context.folder, ".css")) {
    if (context.checkedCss.has(rel)) continue;
    checkCssFile(context, rel, rel);
  }
}

/** Every length counts from the root's text size. The browser's setting is lost once a style sets one. */
function checkTextSize(context: CheckContext): void {
  for (const rel of listFiles(context.folder, ".css")) {
    postcss.parse(readFileSync(pathOf(context.folder, rel), "utf8")).walkRules((rule) => {
      if (!rule.selectors.some((selector) => ROOT_SELECTOR.test(selector))) return;
      rule.walkDecls(/^font(?:-size)?$/, (declaration) => {
        context.report({
          page: rel,
          address: `${rule.selector} { ${declaration.toString()} }`,
          problem: "sets the text size of the whole page, so the one set in the browser has no effect",
        });
      });
    });
  }
}

function checkDocs(context: CheckContext, docs: readonly { readonly path: string }[]): void {
  const expected = new Map<string, string>();
  for (const page of docs) {
    const file = resolveLocalPath(page.path, "index.html", "/");
    if (file === null) continue;
    expected.set(file, page.path);
    if (!context.htmlFiles.has(file)) {
      context.report({ page: file, address: page.path, problem: "page in DOCS was not built" });
    }
  }
  for (const file of context.htmlFiles) {
    if (!file.startsWith("docs/") || expected.has(file)) continue;
    const address = `/${file.slice(0, -".html".length)}`;
    context.report({ page: file, address, problem: "built page isn't in DOCS" });
  }
}

function checkTry(context: CheckContext): void {
  if (existsInFolder(context.folder, "try/index.html")) return;
  context.report({
    page: "try/index.html",
    address: "try/index.html",
    problem: "is missing (run pnpm website:demo)",
  });
}
