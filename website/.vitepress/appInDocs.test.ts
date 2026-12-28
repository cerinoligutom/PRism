// The docs name the settings, the kinds of news and the search filters by hand.
// This compares those names with the app, so a new, renamed or removed one can't
// go unnoticed. Whether a sentence is still true, only a reader can tell.

import { existsSync, globSync, readFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";

import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { createMemoryHistory, createRouter } from "vue-router";

import { trayIconOptionName, type OsName } from "@/lib/platform";
import { IS_VALUES, SEARCH_KEYS } from "@/lib/query";
import { useSettingsStore } from "@/stores/settings";
import SettingsView from "@/views/SettingsView.vue";

const system = vi.hoisted(() => ({ os: "macos" as OsName }));

vi.mock("@/lib/platform", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/lib/platform")>()),
  detectOs: () => system.os,
}));

const ROOT = resolve(import.meta.dirname, "../..");
const SYSTEMS: readonly OsName[] = ["macos", "windows", "linux"];
const KINDS_OF_NEWS = "What gets a dot";

/** What a setting is changed with. A row with only a button isn't one. */
const CONTROLS = "[role=switch], [role=radiogroup], [role=combobox], [role=slider], input";

/** One line each on settings.md. The kinds of news have a table on another page, and the sections come from the app. */
const IN_ONE_LINE: readonly string[] = [KINDS_OF_NEWS, "Sections"];

interface Group {
  readonly title: string;
  readonly settings: readonly { readonly name: string; readonly text: string }[];
}

/** The settings as the window shows them, by the title above them. */
async function settingsOn(os: OsName): Promise<Group[]> {
  system.os = os;
  const pinia = createPinia();
  setActivePinia(pinia);
  useSettingsStore().loaded = true;
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: "/settings/:panel?", component: SettingsView }],
  });
  await router.push("/settings");
  const view = mount(SettingsView, { global: { plugins: [pinia, router] } });

  const groups: Group[] = [];
  for (const link of view.findAll(".settings__nav a")) {
    await router.push(link.attributes("href") ?? "");
    await flushPromises();
    for (const group of view.findAll(".group")) {
      const settings = group
        .findAll(".option")
        .filter((row) => row.find(CONTROLS).exists())
        .map((row) => {
          const name = row.get(".option__name").text();
          // Each system has its own words for where the icon is.
          return {
            name: name === trayIconOptionName(os) ? "Icon" : name,
            text: row.element.querySelector(".option__text")?.textContent.trim() ?? "",
          };
        });
      // A title can have a button beside it.
      const title = group.get(".group__title").element.firstChild?.textContent?.trim() ?? "";
      groups.push({ title, settings });
    }
  }
  view.unmount();
  return groups;
}

function page(name: string): string {
  return readFileSync(join(ROOT, "website/docs", `${name}.md`), "utf8");
}

/** The text below a heading, up to the next one. */
function below(text: string, heading: string): string {
  return text.split(`\n${heading}`)[1]?.split(/\n#+ /)[0] ?? "";
}

/** The cells of every table, without its head. */
function tableRows(text: string): string[][] {
  const lines = text.split("\n");
  const isRule = (line: string | undefined) => line?.startsWith("| ---") ?? false;
  return lines
    .filter((line, index) => line.startsWith("| ") && !isRule(line) && !isRule(lines[index + 1]))
    .map((line) => line.split("|").slice(1, -1).map((cell) => cell.trim()));
}

function codeIn(text: string): string[] {
  return [...text.matchAll(/`([^`]+)`/g)].map((match) => match[1] ?? "");
}

/** What a page explains by its name: in bold at the start of a line in a list, or first in a table. */
function namesOn(text: string): string[] {
  const inLists = [...text.matchAll(/^- \*\*(.+?):?\*\*/gm)].map((match) => match[1] ?? "");
  return [...inLists, ...tableRows(text).map((cells) => cells[0] ?? "")];
}

describe("what the docs name by hand", () => {
  const groups: Record<OsName, readonly Group[]> = { macos: [], windows: [], linux: [] };

  beforeAll(async () => {
    for (const os of SYSTEMS) groups[os] = await settingsOn(os);
  });

  it.each(SYSTEMS)("settings.md has every setting on %s", (os) => {
    const onPage = namesOn(page("settings"));
    const missing = groups[os]
      .filter(({ title }) => !IN_ONE_LINE.includes(title))
      .flatMap(({ settings }) => settings)
      .filter(({ name }) => !onPage.includes(name));
    expect(missing).toEqual([]);
  });

  it("settings.md has none that the app doesn't have", () => {
    const inApp = SYSTEMS.flatMap((os) => groups[os]).flatMap(({ title, settings }) => [
      title,
      ...settings.map(({ name }) => name),
    ]);
    expect(namesOn(page("settings")).filter((name) => !inApp.includes(name))).toEqual([]);
  });

  it.each(SYSTEMS)("notifications.md has every kind of news on %s, with its sentence", (os) => {
    const table = tableRows(below(page("notifications"), "## What you hear about"));
    const onPage = table.map(([name, text]) => ({ name, text }));
    expect(onPage).toEqual(groups[os].find(({ title }) => title === KINDS_OF_NEWS)?.settings);
  });

  it("search.md has every filter, and no others", () => {
    const inApp = [
      ...SEARCH_KEYS.filter((key) => key !== "is").map((key) => `${key}:`),
      ...[...IS_VALUES].map((value) => `is:${value}`),
    ];
    const onPage = tableRows(below(page("search"), "## Filters"))
      .flatMap(([filters]) => codeIn(filters ?? ""))
      .map((filter) => (filter.startsWith("is:") ? filter : filter.replace(/:.*/, ":")));
    expect([...new Set(onPage)].sort()).toEqual(inApp.sort());
  });
});

describe("the list of pages in CLAUDE.md", () => {
  const instructions = readFileSync(join(ROOT, "CLAUDE.md"), "utf8");
  const rows = tableRows(below(instructions, "### The docs stay up to date"));

  it("has every page", () => {
    const listed = rows.flatMap(([, pages]) => codeIn(pages ?? ""));
    const all = globSync("*.md", { cwd: join(ROOT, "website/docs") }).map((file) => basename(file));
    expect([...new Set(listed)].sort()).toEqual(all.sort());
  });

  it("names files that exist", () => {
    const paths = rows.flatMap(([code]) => codeIn(code ?? ""));
    expect(paths.filter((path) => !existsSync(join(ROOT, path)))).toEqual([]);
  });
});
