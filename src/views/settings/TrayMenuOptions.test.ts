import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Settings, TrayMenu } from "@/api/types";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import type { OsName } from "@/lib/platform";
import { SECTION_ORDER } from "@/lib/sections";
import { useSettingsStore } from "@/stores/settings";
import TrayMenuOptions from "./TrayMenuOptions.vue";

const backendMock = vi.hoisted(() => ({
  saveSettings: vi.fn<(settings: Settings) => Promise<Settings>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const DEFAULT_TRAY_MENU: TrayMenu = {
  layout: "folded",
  full_rows: false,
  row_end: "place",
  limit: 15,
};

function settings(trayMenu: Partial<TrayMenu> = {}): Settings {
  return {
    sections: SECTION_ORDER.map((section) => ({ section, visible: true })),
    recent_days: 30,
    signals: {
      conversations: true,
      reviews: true,
      team_reviews: false,
      changes_requested: true,
      problems: true,
      ready: true,
    },
    notifications: true,
    views: [],
    archive_after_days: 30,
    sync_seconds: 60,
    check_for_updates: false,
    tray_icon: true,
    tray_menu: { ...DEFAULT_TRAY_MENU, ...trayMenu },
    told_it_keeps_running: false,
    last_seen_version: null,
  };
}

const mounted: VueWrapper[] = [];

async function setup(os: OsName = "macos", trayMenu: Partial<TrayMenu> = {}) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const store = useSettingsStore();
  store.settings = settings(trayMenu);
  store.loaded = true;
  const wrapper = mount(TrayMenuOptions, {
    props: { os },
    global: { plugins: [pinia] },
    attachTo: document.body,
  });
  mounted.push(wrapper);
  await flushPromises();
  return { wrapper, store };
}

function selectControl(wrapper: VueWrapper, label: string) {
  const found = wrapper
    .findAllComponents(PRismSelect)
    .find((control) => control.props("ariaLabel") === label);
  if (found === undefined) throw new Error(`missing select ${label}`);
  return found;
}

function radioItems(wrapper: VueWrapper, label: string) {
  return wrapper.get(`[aria-label="${label}"]`).findAll('[role="radio"]');
}

describe("TrayMenuOptions", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.saveSettings.mockImplementation(async (next) => next);
  });

  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
    document.body.innerHTML = "";
    vi.restoreAllMocks();
  });

  it("shows the four options as parts without icons", async () => {
    const { wrapper } = await setup();
    const rows = wrapper.findAll(".option--part");
    expect(rows.map((row) => row.find(".option__name").text())).toEqual([
      "Layout",
      "Rows",
      "At the end of a row",
      "Show at most",
    ]);
    for (const row of rows) {
      expect(row.element.firstElementChild?.classList.contains("option__main")).toBe(true);
    }
    expect(wrapper.get('[aria-label="Layout"]').classes()).toContain("segmented--sm");
    expect(wrapper.get('[aria-label="Rows"]').classes()).toContain("segmented--sm");
    expect(wrapper.get('button[aria-label="At the end of a row"]').classes()).toContain(
      "select--sm",
    );
    expect(wrapper.get('button[aria-label="Show at most"]').classes()).toContain("select--sm");
  });

  it.each<[TrayMenu["layout"], string]>([
    ["folded", "What's new on top, and a line for each section that opens its pull requests"],
    ["sections", "The sections of the inbox, with what's new marked"],
    ["list", "What's new first, then what waits for you"],
  ])("describes the %s layout", async (layout, text) => {
    const { wrapper } = await setup("macos", { layout });
    expect(wrapper.text()).toContain(text);
  });

  it.each<[OsName, boolean, string[], string, string]>([
    [
      "macos",
      false,
      ["One line", "Two lines"],
      "The title, and a few words at the end",
      "Point at a row to see who wants what",
    ],
    [
      "macos",
      true,
      ["One line", "Two lines"],
      "The title, and who wants what in a second line",
      "With two lines, it's in the second one",
    ],
    [
      "windows",
      false,
      ["Short", "Full"],
      "The title, and a few words behind it",
      "Choose full rows to see who wants what",
    ],
    [
      "windows",
      true,
      ["Short", "Full"],
      "The title, and who wants what behind it",
      "Full rows say it already",
    ],
    [
      "linux",
      false,
      ["Short", "Full"],
      "The title, and a few words behind it",
      "Choose full rows to see who wants what",
    ],
    [
      "linux",
      true,
      ["Short", "Full"],
      "The title, and who wants what behind it",
      "Full rows say it already",
    ],
  ])(
    "uses the words of %s with full rows %s",
    async (os, fullRows, labels, rowsText, rowEndText) => {
      const { wrapper } = await setup(os, { full_rows: fullRows });
      expect(radioItems(wrapper, "Rows").map((item) => item.text())).toEqual(labels);
      expect(wrapper.text()).toContain(rowsText);
      expect(wrapper.text()).toContain(rowEndText);
    },
  );

  it("saves only the layout it changes", async () => {
    const { wrapper, store } = await setup("macos", {
      layout: "list",
      full_rows: true,
      row_end: "person",
      limit: 30,
    });
    expect(radioItems(wrapper, "Layout").map((item) => item.text())).toEqual([
      "Folded",
      "Sections",
      "List",
    ]);
    await radioItems(wrapper, "Layout")[0]?.trigger("click");
    await flushPromises();
    expect(store.settings.tray_menu).toEqual({
      layout: "folded",
      full_rows: true,
      row_end: "person",
      limit: 30,
    });
    expect(backendMock.saveSettings).toHaveBeenCalledOnce();
    expect(backendMock.saveSettings.mock.calls[0]?.[0].tray_menu).toEqual(
      store.settings.tray_menu,
    );
  });

  it("saves only the rows it changes", async () => {
    const { wrapper, store } = await setup("macos", {
      layout: "sections",
      full_rows: false,
      row_end: "age",
      limit: 20,
    });
    await radioItems(wrapper, "Rows")[1]?.trigger("click");
    await flushPromises();
    expect(store.settings.tray_menu).toEqual({
      layout: "sections",
      full_rows: true,
      row_end: "age",
      limit: 20,
    });
    expect(backendMock.saveSettings.mock.calls[0]?.[0].tray_menu).toEqual(
      store.settings.tray_menu,
    );
  });

  it("saves only the end of a row it changes", async () => {
    const { wrapper, store } = await setup("macos", {
      layout: "sections",
      full_rows: false,
      row_end: "place",
      limit: 10,
    });
    const rowEnd = selectControl(wrapper, "At the end of a row");
    expect(rowEnd.props("modelValue")).toBe("place");
    expect(rowEnd.props("options")).toEqual([
      { value: "place", label: "Repository and number" },
      { value: "person", label: "Person" },
      { value: "age", label: "Age" },
      { value: "nothing", label: "Nothing" },
    ]);
    rowEnd.vm.$emit("update:modelValue", "person");
    await flushPromises();
    expect(store.settings.tray_menu).toEqual({
      layout: "sections",
      full_rows: false,
      row_end: "person",
      limit: 10,
    });
    expect(wrapper.get('button[aria-label="At the end of a row"]').text()).toContain("Person");
  });

  it("saves only the limit it changes", async () => {
    const { wrapper, store } = await setup("macos", {
      layout: "sections",
      full_rows: false,
      row_end: "age",
      limit: 10,
    });
    const limit = selectControl(wrapper, "Show at most");
    expect(limit.props("options")).toEqual([
      { value: "5", label: "5 pull requests" },
      { value: "10", label: "10 pull requests" },
      { value: "15", label: "15 pull requests" },
      { value: "20", label: "20 pull requests" },
      { value: "30", label: "30 pull requests" },
    ]);
    limit.vm.$emit("update:modelValue", "20");
    await flushPromises();
    expect(store.settings.tray_menu).toEqual({
      layout: "sections",
      full_rows: false,
      row_end: "age",
      limit: 20,
    });
  });

  it("shows a limit that is not one of the choices", async () => {
    const { wrapper } = await setup("macos", { limit: 12 });
    const limit = selectControl(wrapper, "Show at most");
    expect(limit.props("options")).toContainEqual({ value: "12", label: "12 pull requests" });
    expect(wrapper.get('button[aria-label="Show at most"]').text()).toContain(
      "12 pull requests",
    );
  });

  it.each<[OsName, string]>([
    ["macos", "With two lines, it's in the second one"],
    ["windows", "Full rows say it already"],
    ["linux", "Full rows say it already"],
  ])("disables the end of a row with full rows on %s and says why", async (os, text) => {
    const { wrapper } = await setup(os, { full_rows: true, row_end: "person" });
    const rowEnd = selectControl(wrapper, "At the end of a row");
    expect(rowEnd.props("disabled")).toBe(true);
    const trigger = wrapper.get('button[aria-label="At the end of a row"]');
    expect(trigger.attributes("disabled")).toBeDefined();
    expect(trigger.text()).toContain("Person");
    expect(wrapper.text()).toContain(text);
  });

  it("leaves the end of a row enabled with one line rows", async () => {
    const { wrapper } = await setup("macos", { full_rows: false });
    expect(selectControl(wrapper, "At the end of a row").props("disabled")).toBe(false);
    const trigger = wrapper.get('button[aria-label="At the end of a row"]');
    expect(trigger.attributes("disabled")).toBeUndefined();
  });
});
