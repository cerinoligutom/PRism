import { defineLoader } from "vitepress";
import { type Downloads, downloads } from "../../../scripts/lib/downloads";
import { allReleases, PRISM } from "../../../scripts/lib/github";

declare const data: Downloads;
export { data };

/** Asks GitHub once per build, so the website always offers the newest version. */
export default defineLoader({
  load: (): Downloads => downloads(allReleases(PRISM)),
});
