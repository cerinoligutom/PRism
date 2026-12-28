import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

import { afterEach, describe, expect, it } from "vitest";

import { checkSite, formatProblem, type SiteProblem } from "./site-check.ts";

const DOCS = [{ path: "/docs/install" }, { path: "/docs/read-a-row" }];
const folders: string[] = [];

afterEach(() => {
  for (const folder of folders.splice(0)) rmSync(folder, { recursive: true, force: true });
});

function page(base: string, title: string, body: string): string {
  return `<!DOCTYPE html>
<html lang="en-AU">
<head>
<meta charset="utf-8">
<title>${title}</title>
<meta name="description" content="A made-up page.">
<link rel="icon" type="image/svg+xml" href="${base}icon.svg">
<link rel="preload stylesheet" href="${base}assets/style.css" as="style">
<link rel="canonical" href="https://cerinoligutom.github.io/PRism/">
<meta property="og:image" content="https://example.test/social.png">
<script type="module" src="${base}assets/app.js"></script>
</head>
<body>
<a class="skip" href="#content">Skip to the content</a>
<main id="content">${body}</main>
</body>
</html>`;
}

function cleanFiles(base: string): Record<string, string> {
  return {
    "index.html": page(
      base,
      "PRism",
      `<h1>PRism</h1>
<a href="${base}docs/install">Install</a>
<a href="${base}docs/install#windows">Windows</a>
<a href="https://github.com/cerinoligutom/PRism">GitHub</a>
<picture>
  <source srcset="${base}shots/dark.webp">
  <img src="${base}shots/light.webp" srcset="${base}shots/light.webp 1x, ${base}shots/dark.webp 2x" alt="A picture">
</picture>
<iframe src="${base}try/index.html?at=%2F" title="PRism"></iframe>`,
    ),
    "docs/install.html": page(
      base,
      "Install - PRism",
      `<h1>Install</h1>
<h2 id="windows">Windows</h2>
<a href="#windows">Windows</a>
<a href="${base}docs/install#windows">This page</a>
<a href="${base}">Home</a>`,
    ),
    "docs/read-a-row.html": page(
      base,
      "Read a row - PRism",
      `<h1>Read a row</h1>
<a href="${base}docs/install#windows">Install</a>`,
    ),
    "404.html": page(base, "404 - PRism", "<h1>This page doesn't exist</h1>"),
    "try/index.html": "<html><body>The demo, which isn't checked as a page.</body></html>",
    "assets/style.css":
      '@font-face { font-family: test; src: url("./font.woff2"); }\n.shot { background: url("../shots/light.webp"); }',
    "assets/app.js": 'console.log("app");',
    "assets/font.woff2": "font",
    "shots/light.webp": "webp",
    "shots/dark.webp": "webp",
    "icon.svg": "<svg></svg>",
  };
}

function makeSite(files: Record<string, string>): string {
  const folder = mkdtempSync(join(tmpdir(), "prism-site-"));
  folders.push(folder);
  for (const [rel, content] of Object.entries(files)) {
    const file = join(folder, ...rel.split("/"));
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, content);
  }
  return folder;
}

function siteWith(base: string, change: (files: Record<string, string>) => void): string {
  const files = cleanFiles(base);
  change(files);
  return makeSite(files);
}

function find(problems: readonly SiteProblem[], page: string, address: string): SiteProblem | undefined {
  return problems.find(
    (problem) => problem.page === page && (problem.address ?? "").includes(address),
  );
}

describe("clean site", () => {
  it.each(["/", "/PRism/"])("passes with the base %s", (base) => {
    const folder = makeSite(cleanFiles(base));

    expect(checkSite(folder, { base, docs: DOCS })).toEqual([]);
  });

  it("uses the pages of DOCS when none are given", () => {
    const folder = makeSite(cleanFiles("/"));

    const problems = checkSite(folder);

    expect(problems.some((problem) => problem.problem === "page in DOCS was not built")).toBe(true);
  });
});

describe("addresses that leave the base", () => {
  it("finds a link written without the base", () => {
    const folder = siteWith("/PRism/", (files) => {
      files["index.html"] = files["index.html"]!.replace(
        "</main>",
        '<a href="/docs/install">Without base</a></main>',
      );
    });

    const problems = checkSite(folder, { base: "/PRism/", docs: DOCS });

    expect(find(problems, "index.html", "/docs/install")?.problem).toBe(
      'link leaves the website, whose addresses start with "/PRism/"',
    );
  });

  it("finds a picture written without the base", () => {
    const folder = siteWith("/PRism/", (files) => {
      files["index.html"] = files["index.html"]!.replace(
        "</main>",
        '<img src="/shots/light.webp" alt="Without base"></main>',
      );
    });

    const problems = checkSite(folder, { base: "/PRism/", docs: DOCS });

    expect(find(problems, "index.html", "/shots/light.webp")?.problem).toBe(
      'picture leaves the website, whose addresses start with "/PRism/"',
    );
  });

  it("finds a relative address that climbs out of the base", () => {
    const folder = siteWith("/PRism/", (files) => {
      files["docs/install.html"] = files["docs/install.html"]!.replace(
        "</main>",
        '<img src="../../../shots/light.webp" alt="Climbs out"></main>',
      );
    });

    const problems = checkSite(folder, { base: "/PRism/", docs: DOCS });

    expect(find(problems, "docs/install.html", "../../../shots/light.webp")?.problem).toBe(
      'picture leaves the website, whose addresses start with "/PRism/"',
    );
  });

  it("finds a srcset, frame, link and stylesheet url without the base", () => {
    const folder = siteWith("/PRism/", (files) => {
      files["index.html"] = files["index.html"]!.replace(
        "</head>",
        '<link rel="stylesheet" href="/assets/no-base.css"></head>',
      );
      files["index.html"] = files["index.html"]!.replace(
        "</main>",
        `<img src="/PRism/shots/light.webp" srcset="/shots/no-base.webp 2x" alt="No base">
<iframe src="/try/no-base.html" title="No base"></iframe></main>`,
      );
      files["assets/style.css"] += '\n.x { background: url("/assets/no-base.woff2"); }';
    });

    const problems = checkSite(folder, { base: "/PRism/", docs: DOCS });
    const leaves = (page: string, address: string): string | undefined =>
      find(problems, page, address)?.problem;
    const message = 'leaves the website, whose addresses start with "/PRism/"';

    expect(leaves("index.html", "/shots/no-base.webp")).toBe(`picture in srcset ${message}`);
    expect(leaves("index.html", "/try/no-base.html")).toBe(`frame ${message}`);
    expect(leaves("index.html", "/assets/no-base.css")).toBe(`stylesheet ${message}`);
    expect(leaves("index.html", "/assets/no-base.woff2")).toBe(
      `url(...) in stylesheet "assets/style.css" ${message}`,
    );
  });
});

describe("the text size set in the browser", () => {
  it.each([
    ["html { font-size: 16px; }"],
    ['html[data-text-size="large"] { font-size: 18px; }'],
    [":root { font: 16px sans-serif; }"],
    ["@media (width > 40rem) { .a, :root { font-size: 18px; } }"],
  ])("finds a stylesheet that overrides it: %s", (css) => {
    const folder = siteWith("/", (files) => {
      files["assets/style.css"] += `\n${css}`;
    });

    const problems = checkSite(folder, { base: "/", docs: DOCS });

    expect(problems.map((problem) => problem.problem)).toEqual([
      "sets the text size of the whole page, so the one set in the browser has no effect",
    ]);
  });

  it.each([
    ["body { font-size: 1.0625rem; }"],
    ["html { scrollbar-gutter: stable; }"],
    [":root { --font-mono: monospace; }"],
    [':root[data-theme="light"] .title { font-size: 2rem; }'],
    ["html-like { font-size: 16px; }"],
  ])("accepts a stylesheet that leaves it: %s", (css) => {
    const folder = siteWith("/", (files) => {
      files["assets/style.css"] += `\n${css}`;
    });

    expect(checkSite(folder, { base: "/", docs: DOCS })).toEqual([]);
  });
});

describe("broken links, missing files and bad page content", () => {
  it("names the page and the dead link", () => {
    const folder = siteWith("/PRism/", (files) => {
      files["docs/install.html"] = files["docs/install.html"]!.replace(
        "</main>",
        '<a href="/PRism/docs/missing">Missing</a></main>',
      );
    });

    const problems = checkSite(folder, { base: "/PRism/", docs: DOCS });

    expect(find(problems, "docs/install.html", "/PRism/docs/missing")?.problem).toContain(
      "doesn't lead to a file",
    );
  });

  it("finds a dead part on another page and on the same page", () => {
    const folder = siteWith("/", (files) => {
      files["docs/install.html"] = files["docs/install.html"]!.replace(
        "</main>",
        '<a href="/docs/install#nope">Nope</a><a href="#nowhere">Nowhere</a></main>',
      );
    });

    const problems = checkSite(folder, { base: "/", docs: DOCS });

    expect(find(problems, "docs/install.html", "/docs/install#nope")?.problem).toContain(
      'has no id "nope" on "docs/install.html"',
    );
    expect(find(problems, "docs/install.html", "#nowhere")?.problem).toContain('has no id "nowhere"');
  });

  it("finds a missing picture in srcset", () => {
    const folder = siteWith("/", (files) => {
      files["index.html"] = files["index.html"]!.replace(
        " 1x, /shots/dark.webp 2x",
        " 1x, /shots/missing.webp 2x",
      );
    });

    const problems = checkSite(folder, { base: "/", docs: DOCS });

    expect(find(problems, "index.html", "/shots/missing.webp")?.problem).toContain(
      "picture in srcset doesn't exist",
    );
  });

  it("finds a script from another server", () => {
    const folder = siteWith("/", (files) => {
      files["index.html"] = files["index.html"]!.replace(
        "</main>",
        '<script src="https://cdn.example.test/app.js"></script></main>',
      );
    });

    const problems = checkSite(folder, { base: "/", docs: DOCS });

    expect(find(problems, "index.html", "https://cdn.example.test/app.js")?.problem).toContain(
      "script comes from another server",
    );
  });

  it("finds a font from another server in a stylesheet, naming the page and address", () => {
    const folder = siteWith("/", (files) => {
      files["assets/style.css"] +=
        '\n@font-face { font-family: remote; src: url("https://fonts.example.test/x.woff2"); }';
    });

    const problems = checkSite(folder, { base: "/", docs: DOCS });
    const problem = find(problems, "index.html", "https://fonts.example.test/x.woff2");

    expect(problem?.problem).toContain('stylesheet "assets/style.css" comes from another server');
    expect(problems.map(formatProblem).some((line) => line.includes("https://fonts.example.test/x.woff2"))).toBe(
      true,
    );
  });

  it("finds a missing local file in a stylesheet", () => {
    const folder = siteWith("/", (files) => {
      files["assets/style.css"] += '\n.x { background: url("./missing.woff2"); }';
    });

    const problems = checkSite(folder, { base: "/", docs: DOCS });

    expect(find(problems, "index.html", "./missing.woff2")?.problem).toContain(
      'doesn\'t exist (looked for "assets/missing.woff2")',
    );
  });

  it("finds a page that isn't in DOCS", () => {
    const folder = siteWith("/", (files) => {
      files["docs/extra.html"] = page("/", "Extra - PRism", "<h1>Extra</h1>");
    });

    const problems = checkSite(folder, { base: "/", docs: DOCS });

    expect(find(problems, "docs/extra.html", "/docs/extra")?.problem).toBe(
      "built page isn't in DOCS",
    );
  });

  it("finds a page of DOCS that wasn't built", () => {
    const folder = siteWith("/", (files) => {
      delete files["docs/read-a-row.html"];
    });

    const problems = checkSite(folder, { base: "/", docs: DOCS });

    expect(find(problems, "docs/read-a-row.html", "/docs/read-a-row")?.problem).toBe(
      "page in DOCS was not built",
    );
  });

  it("finds a missing try page", () => {
    const folder = siteWith("/", (files) => {
      delete files["try/index.html"];
    });

    const problems = checkSite(folder, { base: "/", docs: DOCS });

    expect(find(problems, "try/index.html", "try/index.html")?.problem).toContain("is missing");
  });

  it("finds a picture without an alt", () => {
    const folder = siteWith("/", (files) => {
      files["index.html"] = files["index.html"]!.replace(
        "</main>",
        '<img src="/shots/light.webp"></main>',
      );
    });

    const problems = checkSite(folder, { base: "/", docs: DOCS });

    expect(find(problems, "index.html", "/shots/light.webp")?.problem).toBe("<img> has no alt");
  });

  it("checks the heading, title and description of every page", () => {
    const folder = siteWith("/", (files) => {
      files["docs/read-a-row.html"] = page(
        "/",
        "",
        "<h1>One</h1><h1>Two</h1>",
      ).replace('<meta name="description" content="A made-up page.">', "");
    });

    const problems = checkSite(folder, { base: "/", docs: DOCS });

    expect(problems.some((problem) => problem.problem === "has 2 <h1> elements")).toBe(true);
    expect(problems.some((problem) => problem.problem === "has no <title>")).toBe(true);
    expect(problems.some((problem) => problem.problem === "has no description")).toBe(true);
  });
});
