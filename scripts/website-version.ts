// Says which version the website is about: the one it offers to download.
// pages.yml builds the website from the code of that version.
//
// Usage, with `gh` signed in or GH_TOKEN set:
//   node scripts/website-version.ts   -> v2.0.0-alpha.9
//
// Run directly by Node, which strips the types.

import { offered } from "./lib/downloads.ts";
import { allReleases, PRISM } from "./lib/github.ts";

console.log(offered(allReleases(process.env.GITHUB_REPOSITORY ?? PRISM)).tag_name);
