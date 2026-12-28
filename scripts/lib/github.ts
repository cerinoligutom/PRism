// What the scripts and the website ask GitHub, with `gh` signed in or GH_TOKEN set.

import { execFileSync } from "node:child_process";
import type { Release } from "./updates.ts";

export const PRISM = "cerinoligutom/PRism";

/** The answer for a path below a repository's releases. */
export function askReleases(repository: string, path: string, ...options: readonly string[]): string {
  return execFileSync("gh", ["api", ...options, `repos/${repository}/releases${path}`], {
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
}

export function allReleases(repository: string): Release[] {
  const pages = askReleases(repository, "?per_page=100", "--paginate", "--slurp");
  return (JSON.parse(pages) as Release[][]).flat();
}
