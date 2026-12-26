import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { AtLogin, Settings } from "@/api/types";
import { SECTION_ORDER } from "@/lib/sections";
import type { OsName } from "@/lib/platform";
import { useSettingsStore } from "@/stores/settings";
import InboxPanel from "./InboxPanel.vue";

const backendMock = vi.hoisted(() => ({
  saveSettings: vi.fn<(settings: Settings) => Promise<Settings>>(),
  getAtLogin: vi.fn<() => Promise<AtLogin>>(),
  setAtLogin: vi.fn<(on: boolean) => Promise<AtLogin>>(),
  openLoginSettings: vi.fn<() => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const platformMock = vi.hoisted(() => ({ os: "macos" as OsName }));

vi.mock("@/lib/platform", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/lib/platform")>();
  return {
    ...actual,
    detectOs: () => platformMock.os,
  };
});

function settings(overrides: Partial<Settings> = {}): Settings {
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
    told_it_keeps_running: false,
    last_seen_version: null,
    ...overrides,
  };
}

async function setup(overrides: Partial<Settings> = {}) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const store = useSettingsStore();
  store.settings = settings(overrides);
  store.loaded = true;
  const wrapper = mount(InboxPanel, {
    global: { plugins: [pinia] },
    attachTo: document.body,
  });
  mounted.push(wrapper);
  await flushPromises();
  return { wrapper, store };
}

function order(store: ReturnType<typeof useSettingsStore>): string[] {
  return store.settings.sections.map((item) => item.section);
}

function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  const promise = new Promise<T>((res) => {
    resolve = res;
  });
  return { promise, resolve };
}

const mounted: Array<{ unmount: () => void }> = [];

describe("InboxPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    platformMock.os = "macos";
    window.localStorage.clear();
    backendMock.saveSettings.mockImplementation(async (next) => next);
    backendMock.getAtLogin.mockResolvedValue("off");
    backendMock.setAtLogin.mockImplementation(async (on) => (on ? "on" : "off"));
    backendMock.openLoginSettings.mockResolvedValue(undefined);
  });

  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
    document.body.innerHTML = "";
  });

  it("moves sections, keeps focus on the pressed arrow and announces the position", async () => {
    const { wrapper, store } = await setup();
    expect(wrapper.text()).not.toContain("Back to the usual order");
    const up = wrapper.get('button[data-section="needs_action"][data-dir="up"]');
    await up.trigger("click");
    await flushPromises();
    expect(order(store).slice(0, 3)).toEqual([
      "needs_reply",
      "needs_action",
      "needs_review",
    ]);
    expect(store.settings.sections[1]?.visible).toBe(true);
    expect(document.activeElement?.getAttribute("data-section")).toBe("needs_action");
    expect(document.activeElement?.getAttribute("data-dir")).toBe("up");
    expect(wrapper.text()).toContain("Needs action is now second of 8");
    expect(wrapper.text()).toContain("Back to the usual order");
  });

  it("does not move the first up or the last down, and keeps those arrows focusable", async () => {
    const { wrapper, store } = await setup();
    const first = wrapper.get('button[data-section="needs_reply"][data-dir="up"]');
    expect(first.attributes("aria-disabled")).toBe("true");
    expect(first.attributes("disabled")).toBeUndefined();
    (first.element as HTMLButtonElement).focus();
    expect(document.activeElement).toBe(first.element);
    await first.trigger("click");
    expect(order(store)).toEqual(SECTION_ORDER);
    const last = wrapper.get('button[data-section="merging"][data-dir="down"]');
    expect(last.attributes("aria-disabled")).toBe("true");
    expect(last.attributes("disabled")).toBeUndefined();
    await last.trigger("click");
    expect(order(store)).toEqual(SECTION_ORDER);
  });

  it("uses the same controls in the order name, up, down and switch", async () => {
    const { wrapper } = await setup();
    const row = wrapper.findAll(".option").find((option) =>
      option.text().includes("Needs action"),
    );
    const controls = row?.get(".section-controls");
    const buttons = controls?.findAll("button") ?? [];
    expect(buttons.map((button) => button.attributes("data-dir") ?? button.attributes("role"))).toEqual([
      "up",
      "down",
      "switch",
    ]);
    expect(row?.text().indexOf("Needs action")).toBeLessThan(
      row?.html().indexOf("section-controls") ?? -1,
    );
  });

  it("hides a section and resetting keeps the switches alone", async () => {
    const { wrapper, store } = await setup();
    const team = wrapper.get('button[aria-label="Show Needs your teams\' review"]');
    await team.trigger("click");
    await flushPromises();
    expect(store.settings.sections.find((item) => item.section === "team_review")?.visible).toBe(
      false,
    );
    await wrapper.get('button[data-section="merging"][data-dir="up"]').trigger("click");
    await flushPromises();
    expect(store.settings.sections.find((item) => item.section === "team_review")?.visible).toBe(
      false,
    );
    const reset = wrapper.findAll("button").find((button) =>
      button.text().includes("Back to the usual order"),
    );
    await reset?.trigger("click");
    await flushPromises();
    expect(order(store)).toEqual(SECTION_ORDER);
    expect(store.settings.sections.find((item) => item.section === "team_review")?.visible).toBe(
      false,
    );
    expect(document.activeElement?.getAttribute("data-dir")).toBe("down");
    expect(document.activeElement?.getAttribute("data-section")).toBe(SECTION_ORDER[0]);
  });

  it("saves notifications and says where to allow them if none arrive", async () => {
    const { wrapper, store } = await setup({ notifications: false });
    expect(wrapper.text()).toContain("If none arrive, allow PRism");
    const toggle = wrapper.get('button[aria-label="Desktop notifications"]');
    await toggle.trigger("click");
    await flushPromises();
    expect(store.settings.notifications).toBe(true);
    expect(backendMock.saveSettings).toHaveBeenCalledWith(
      expect.objectContaining({ notifications: true }),
    );
  });

  it.each<[OsName, string, string]>([
    [
      "macos",
      "Icon in the menu bar",
      "Says how many pull requests have something new, and lists them",
    ],
    [
      "windows",
      "Icon next to the clock",
      "Says how many pull requests have something new, and lists them. Without it, PRism quits when you close its window.",
    ],
    [
      "linux",
      "Icon in the top bar or panel",
      "Says how many pull requests have something new, and lists them. Without it, PRism quits when you close its window. GNOME only shows it with an extension such as AppIndicator.",
    ],
  ])("shows and saves the icon setting on %s", async (os, name, text) => {
    platformMock.os = os;
    const { wrapper, store } = await setup();
    const row = wrapper.findAll(".option").find((option) => option.text().includes(name));
    expect(row).toBeDefined();
    expect(row?.text()).toContain(text);
    await wrapper.get(`button[aria-label="${name}"]`).trigger("click");
    await flushPromises();
    expect(store.settings.tray_icon).toBe(false);
    expect(backendMock.saveSettings).toHaveBeenCalledWith(
      expect.objectContaining({ tray_icon: false }),
    );
  });

  it.each<OsName>(["macos", "windows", "linux"])(
    "shows the login setting on %s and keeps it in the system",
    async (os) => {
      platformMock.os = os;
      const { wrapper } = await setup();
      expect(wrapper.text()).toContain("In the background, without its window");
      const toggle = wrapper.get('button[aria-label="Open PRism when you log in"]');
      expect(toggle.classes()).not.toContain("on");
      await toggle.trigger("click");
      await flushPromises();
      expect(backendMock.setAtLogin).toHaveBeenCalledWith(true);
      expect(
        wrapper.get('button[aria-label="Open PRism when you log in"]').classes(),
      ).toContain("on");
      expect(backendMock.saveSettings).not.toHaveBeenCalled();
    },
  );

  it.each<[OsName, string]>([
    ["windows", "Icon next to the clock"],
    ["linux", "Icon in the top bar or panel"],
  ])("says on %s that PRism opens with its window while the icon is off", async (os, name) => {
    platformMock.os = os;
    const { wrapper } = await setup({ tray_icon: false });
    expect(wrapper.text()).toContain("With its window, because its icon is turned off");
    expect(wrapper.text()).not.toContain("In the background, without its window");
    await wrapper.get(`button[aria-label="${name}"]`).trigger("click");
    await flushPromises();
    expect(wrapper.text()).toContain("In the background, without its window");
  });

  it("keeps the background text on macOS while the icon is off", async () => {
    const { wrapper } = await setup({ tray_icon: false });
    expect(wrapper.text()).toContain("In the background, without its window");
    expect(wrapper.text()).not.toContain("With its window");
  });

  it("shows the blocked text, turns the switch off and opens System Settings", async () => {
    backendMock.getAtLogin.mockResolvedValueOnce("blocked");
    const { wrapper } = await setup();
    expect(wrapper.text()).toContain(
      "macOS doesn't allow it yet. Turn on PRism in System Settings, under General and Login Items.",
    );
    const row = wrapper
      .findAll(".option")
      .find((option) => option.text().includes("Open PRism when you log in"));
    expect(row).toBeDefined();
    const controls = row?.get(".option__control");
    const buttons = controls?.findAll("button") ?? [];
    expect(buttons[0]?.text()).toBe("Open System Settings");
    expect(buttons[1]?.attributes("role")).toBe("switch");
    expect(buttons[1]?.classes()).not.toContain("on");
    await buttons[0]?.trigger("click");
    await flushPromises();
    expect(backendMock.openLoginSettings).toHaveBeenCalledOnce();
  });

  it("disables the login switch until the system has answered", async () => {
    const slow = deferred<AtLogin>();
    backendMock.getAtLogin.mockReturnValueOnce(slow.promise);
    const { wrapper } = await setup();
    const toggle = wrapper.get('button[aria-label="Open PRism when you log in"]');
    expect(toggle.attributes("disabled")).toBeDefined();
    slow.resolve("off");
    await flushPromises();
    expect(
      wrapper.get('button[aria-label="Open PRism when you log in"]').attributes("disabled"),
    ).toBeUndefined();
  });
});
