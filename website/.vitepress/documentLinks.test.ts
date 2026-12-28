// The README, the wiki and a few other files link to the website. Its build only
// checks the links between its own pages, so a renamed heading would break these
// unnoticed.

import { existsSync, globSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

import { describe, expect, it } from "vitest";

const ROOT = resolve(import.meta.dirname, "../..");
const DOCUMENTS = ["*.md", "docs/wiki/*.md", ".github/**/*.{md,yml}", "src-tauri/installer/*.xml"];
const ADDRESS = /https:\/\/prism\.zeferinix\.com[^\s()<>"'`]*/g;

function linksIn(file: string): { file: string; address: string }[] {
  const text = readFileSync(join(ROOT, file), "utf8");
  return [...text.matchAll(ADDRESS)].map(([address]) => ({ file, address }));
}

/** Only headings with an id of their own count, because one made from the words changes with them. */
function problemWith(address: string): string | undefined {
  const { pathname, hash } = new URL(address);
  const source = join(ROOT, "website", `${pathname === "/" ? "index" : pathname}.md`);
  if (!existsSync(source)) return "no such page";
  if (hash !== "" && !readFileSync(source, "utf8").includes(`{${hash}}`)) return "no such heading";
  return undefined;
}

describe("links from the documents to the website", () => {
  const links = globSync(DOCUMENTS, { cwd: ROOT }).flatMap(linksIn);

  it.each(["README.md", "docs/wiki/Home.md", ".github/ISSUE_TEMPLATE/config.yml"])(
    "finds the ones in %s",
    (file) => {
      expect(links.map((link) => link.file)).toContain(file);
    },
  );

  it.each(links)("$file: $address", ({ address }) => {
    expect(problemWith(address)).toBeUndefined();
  });

  it.each([
    ["https://prism.zeferinix.com/docs/faq", "no such page"],
    ["https://prism.zeferinix.com/docs/install#nowhere", "no such heading"],
  ])("would find that %s leads nowhere", (address, problem) => {
    expect(problemWith(address)).toBe(problem);
  });
});
