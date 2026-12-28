// Checks the built website for dead links, missing parts, files from another
// server and styles that override the browser's text size.
// Usage: node scripts/check-website.ts [folder]
//
// Run directly by Node, which strips the types. pnpm website:build runs it at
// the end, and WEBSITE_URL sets the base when the site is built below one.

import { existsSync, statSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { baseFromWebsiteUrl } from "./lib/site-links.ts";
import { checkSite, formatProblem } from "./lib/site-check.ts";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const DEFAULT_FOLDER = resolve(ROOT, "website/.vitepress/dist");

const [folderArgument, ...rest] = process.argv.slice(2);
if (rest.length > 0) {
  console.error("usage: check-website.ts [folder]");
  process.exitCode = 2;
} else {
  const folder = folderArgument === undefined ? DEFAULT_FOLDER : resolve(folderArgument);
  if (!existsSync(folder) || !statSync(folder).isDirectory()) {
    console.error(`check-website: ${folder} is not a folder`);
    process.exitCode = 1;
  } else {
    run(folder);
  }
}

function run(folder: string): void {
  const websiteUrl = process.env.WEBSITE_URL;
  const base = websiteUrl === undefined || websiteUrl === "" ? "/" : baseFromWebsiteUrl(websiteUrl);
  const problems = checkSite(folder, { base });
  if (problems.length === 0) {
    console.log(`check-website: ${folder} has no problems`);
    return;
  }
  for (const problem of problems) console.error(formatProblem(problem));
  const plural = problems.length === 1 ? "problem" : "problems";
  console.error(`check-website: ${problems.length} ${plural} in ${folder}`);
  process.exitCode = 1;
}
