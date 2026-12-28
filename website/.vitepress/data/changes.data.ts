import { readFileSync } from "node:fs";
import { dirname } from "node:path";
import { createMarkdownRenderer, defineLoader } from "vitepress";
import { parseChangelog } from "../../../src/lib/changelogSections.ts";

export interface ChangeVersion {
  readonly version: string;
  readonly date: string;
  readonly dateLabel: string;
  readonly html: string;
}

export interface Changes {
  readonly versions: readonly ChangeVersion[];
}

declare const data: Changes;
export { data };

function formatDate(date: string): string {
  if (date === "") return "";
  const parsed = new Date(`${date}T00:00:00Z`);
  if (Number.isNaN(parsed.getTime())) return date;
  return new Intl.DateTimeFormat("en-AU", {
    day: "numeric",
    month: "long",
    year: "numeric",
    timeZone: "UTC",
  }).format(parsed);
}

/** Changelog headings are not link targets, and repeated part names must stay unique. */
function withoutHeadingLinks(html: string): string {
  return html
    .replace(/\s*<a class="header-anchor"[\s\S]*?<\/a>/g, "")
    .replace(/<(h[2-6]) id="[^"]*" tabindex="-1">/g, "<$1>");
}

/** Renders CHANGELOG.md for the "What's new" page, newest version first. */
export default defineLoader({
  watch: ["../../../CHANGELOG.md"],
  async load(files): Promise<Changes> {
    const [file] = files;
    if (file === undefined) throw new Error("CHANGELOG.md is missing");
    const raw = readFileSync(file, "utf8");
    const renderer = await createMarkdownRenderer(
      dirname(file),
      { headers: { level: [2, 3] } },
      "/",
    );
    const entries = parseChangelog(raw, { includeUnreleased: true });
    const versions: ChangeVersion[] = [];
    for (const entry of entries) {
      versions.push({
        version: entry.version,
        date: entry.date,
        dateLabel: formatDate(entry.date),
        html: withoutHeadingLinks(await renderer.renderAsync(entry.body)),
      });
    }
    return { versions };
  },
});
