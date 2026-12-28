import type { Page } from "playwright-core";

export interface Box {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

export interface Part {
  readonly path: string;
  /** What to cut out: all elements a selector finds, or a box. The whole window without it. */
  readonly clip?: string | Box;
  /** Space of the page around those elements. -1 leaves out a border of their own. */
  readonly room?: number;
  /** Take only the first element the selector finds. */
  readonly first?: boolean;
  readonly steps?: (page: Page) => Promise<void>;
  /** Folds every section but the first, so that all of them fit. */
  readonly fold?: boolean;
}

export interface Picture {
  readonly name: string;
  /** `docs` pictures have a coloured backdrop; `site` pictures are bare cuts. */
  readonly output: "docs" | "site";
  readonly width: number;
  readonly height: number;
  readonly backdrop?: { readonly width: number; readonly room: number };
  readonly parts: readonly Part[];
}

const PR = "/?pr=1:PR_kwDO_mock_482";
const ROW_PATH = "/list/all?q=is:new";
const rowClip = (number: number): string =>
  `article.row[data-row-key$="${number}"]`;

export const PICTURES: readonly Picture[] = [
  { name: "overview", output: "docs", width: 1280, height: 800,
    backdrop: { width: 1360, room: 40 }, parts: [{ path: PR }] },
  { name: "window", output: "site", width: 1280, height: 800, parts: [{ path: PR }] },
  { name: "row-482", output: "site", width: 1000, height: 900,
    parts: [{ path: ROW_PATH, clip: rowClip(482) }] },
  { name: "row-101", output: "site", width: 1000, height: 900,
    parts: [{ path: ROW_PATH, clip: rowClip(101) }] },
  { name: "row-1188", output: "site", width: 1000, height: 900,
    parts: [{ path: ROW_PATH, clip: rowClip(1188) }] },
  { name: "row-1204", output: "site", width: 1000, height: 900,
    parts: [{ path: ROW_PATH, clip: rowClip(1204) }] },
  { name: "thread", output: "site", width: 1240, height: 3200,
    parts: [{ path: PR, clip: "[data-ask-key]", first: true }] },
  { name: "signals", output: "site", width: 1640, height: 3200,
    parts: [{ path: PR, clip: ".identity, .stats", room: 16 }] },
  { name: "stats", output: "site", width: 1048, height: 784,
    parts: [{ path: "/stats", clip: "main",
      steps: (page) => page.getByRole("radio", { name: "12 months" }).click() }] },
  { name: "guide-figure", output: "site", width: 1000, height: 900,
    parts: [{ path: "/guide", clip: ".parts", room: 6 }] },
  { name: "view-options", output: "site", width: 1048, height: 700,
    parts: [{ path: "/", clip: ".prism-popover__content", room: -1,
      steps: (page) => page.getByRole("button", { name: "View options" }).click() }] },
  { name: "appearance", output: "site", width: 1048, height: 700,
    parts: [{ path: "/settings/appearance", clip: ".options", room: -1 }] },
  { name: "access", output: "site", width: 1048, height: 760,
    parts: [{ path: "/settings/accounts",
      clip: 'section.group:has-text("What PRism can access")', room: 14 }] },
  { name: "sections", output: "site", width: 912, height: 700,
    parts: [{ path: "/", clip: "main", fold: true }] },
  { name: "search", output: "site", width: 912, height: 470,
    parts: [{ path: "/list/authored?group=repository&q=is:failing", clip: "main" }] },
  { name: "activity", output: "site", width: 912, height: 594,
    parts: [{ path: "/activity", clip: "main" }] },
];

export function pickPictures(args: readonly string[]): readonly Picture[] {
  if (args.length === 0) return PICTURES;
  const unknown = args.filter((arg) => !PICTURES.some((picture) => picture.name === arg));
  if (unknown.length === 0) return PICTURES.filter((picture) => args.includes(picture.name));
  const known = PICTURES.map((picture) => picture.name).join(", ");
  throw new Error(`Unknown picture: ${unknown.join(", ")}. Known names: ${known}`);
}
