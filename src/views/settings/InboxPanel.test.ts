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
    tray_menu: { layout: "folded", full_rows: false, row_end: "place", limit: 15 },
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
  await new Promise((resolve) => setTimeout(resolve, 1));
  layoutSections();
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

function sectionRows(): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>("li.sortable__row"));
}

function resetButton(): HTMLButtonElement {
  const found = Array.from(document.querySelectorAll("button")).find((button) =>
    button.textContent?.includes("Back to the usual order"),
  );
  if (found === undefined) throw new Error("missing reset button");
  return found;
}

function layoutSections(): void {
  for (const row of sectionRows()) {
    const indexOf = (): number => sectionRows().indexOf(row);
    Object.defineProperty(row, "offsetTop", {
      configurable: true,
      get: () => indexOf() * 53,
    });
    Object.defineProperty(row, "offsetHeight", { configurable: true, get: () => 52 });
    row.getBoundingClientRect = () => {
      const transform = /translateY\((-?[\d.]+)px\)/.exec(row.style.transform)?.[1];
      const shift = transform === undefined ? 0 : Number(transform);
      return new DOMRect(0, indexOf() * 53 + shift, 600, 52);
    };
  }
}

function pointer(type: string, init: PointerEventInit): PointerEvent {
  return new PointerEvent(type, {
    bubbles: true,
    cancelable: true,
    isPrimary: true,
    pointerId: 1,
    pointerType: "mouse",
    button: 0,
    buttons: 1,
    ...init,
  });
}

function drag(row: HTMLElement, fromY: number, toY: number): void {
  row.dispatchEvent(pointer("pointerdown", { clientY: fromY }));
  window.dispatchEvent(pointer("pointermove", { clientY: toY }));
  window.dispatchEvent(pointer("pointerup", { clientY: toY }));
}

function pressKey(
  element: Element,
  key: string,
  init: KeyboardEventInit = {},
): KeyboardEvent {
  const event = new KeyboardEvent("keydown", {
    key,
    bubbles: true,
    cancelable: true,
    ...init,
  });
  element.dispatchEvent(event);
  return event;
}

describe("InboxPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    // The fixed clock makes Vue take a pointer event for a repeat of its listener.
    vi.useRealTimers();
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
    document.documentElement.classList.remove("is-grabbing");
    vi.restoreAllMocks();
  });

  it("drags sections, keeps the switches and announces the position", async () => {
    const { wrapper, store } = await setup({
      sections: SECTION_ORDER.map((section) => ({
        section,
        visible: section !== "team_review",
      })),
    });
    expect(wrapper.text()).not.toContain("Back to the usual order");
    expect(wrapper.text()).toContain(
      "The inbox shows them in this order. Drag a section to move it.",
    );
    const row = sectionRows()[2];
    if (row === undefined) throw new Error("missing section row");
    drag(row, 100, 60);
    await flushPromises();
    expect(order(store).slice(0, 3)).toEqual([
      "needs_reply",
      "needs_action",
      "needs_review",
    ]);
    expect(store.settings.sections[1]?.visible).toBe(true);
    expect(store.settings.sections.find((item) => item.section === "team_review")?.visible).toBe(
      false,
    );
    expect(backendMock.saveSettings).toHaveBeenCalledOnce();
    expect(document.activeElement).toBe(document.body);
    expect(wrapper.text()).toContain("Needs action is now second of 8");
    expect(wrapper.text()).toContain("Back to the usual order");
  });

  it("moves sections with the arrow keys on the handle, glides and announces the position", async () => {
    const animate = vi
      .spyOn(HTMLElement.prototype, "animate")
      .mockReturnValue({} as Animation);
    const { wrapper, store } = await setup();
    const handle = wrapper.get('button[data-grip="needs_action"]');
    (handle.element as HTMLButtonElement).focus();
    const event = pressKey(handle.element, "ArrowUp");
    await flushPromises();
    expect(event.defaultPrevented).toBe(true);
    expect(order(store).slice(0, 3)).toEqual([
      "needs_reply",
      "needs_action",
      "needs_review",
    ]);
    expect(store.settings.sections[1]?.visible).toBe(true);
    expect(backendMock.saveSettings).toHaveBeenCalledOnce();
    expect(document.activeElement?.getAttribute("data-grip")).toBe("needs_action");
    expect(wrapper.text()).toContain("Needs action is now second of 8");
    expect(wrapper.text()).toContain("Back to the usual order");
    expect(animate).toHaveBeenCalledTimes(2);
    expect(animate).toHaveBeenCalledWith(
      [
        { transform: "translateY(53px)", zIndex: 1 },
        { transform: "none", zIndex: 1 },
      ],
      { duration: 150, easing: "ease-out", composite: "add" },
    );
    expect(animate).toHaveBeenCalledWith(
      [{ transform: "translateY(-53px)" }, { transform: "none" }],
      { duration: 150, easing: "ease-out", composite: "add" },
    );
  });

  it("blocks other keys while a row is held and lets go with the right section", async () => {
    const { wrapper, store } = await setup();
    const handle = wrapper.get('button[data-grip="needs_action"]');
    (handle.element as HTMLButtonElement).focus();
    handle.element.dispatchEvent(pointer("pointerdown", { clientY: 100 }));
    window.dispatchEvent(pointer("pointermove", { clientY: 60 }));
    await flushPromises();
    expect(document.documentElement.classList.contains("is-grabbing")).toBe(true);
    const keyEvent = pressKey(handle.element, "ArrowDown");
    expect(keyEvent.defaultPrevented).toBe(true);
    await flushPromises();
    expect(order(store)).toEqual(SECTION_ORDER);
    expect(backendMock.saveSettings).not.toHaveBeenCalled();
    window.dispatchEvent(pointer("pointerup", { clientY: 60 }));
    await flushPromises();
    expect(order(store).slice(0, 3)).toEqual([
      "needs_reply",
      "needs_action",
      "needs_review",
    ]);
    expect(backendMock.saveSettings).toHaveBeenCalledOnce();
    expect(document.activeElement?.getAttribute("data-grip")).toBe("needs_action");
    expect(wrapper.text()).toContain("Needs action is now second of 8");
  });

  it("does nothing at the first and last place and leaves modified arrow keys alone", async () => {
    const { wrapper, store } = await setup();
    const first = wrapper.get('button[data-grip="needs_reply"]');
    const last = wrapper.get('button[data-grip="merging"]');
    expect(first.attributes("disabled")).toBeUndefined();
    (first.element as HTMLButtonElement).focus();
    expect(document.activeElement).toBe(first.element);
    expect(pressKey(first.element, "ArrowUp").defaultPrevented).toBe(true);
    await flushPromises();
    expect(order(store)).toEqual(SECTION_ORDER);
    expect(backendMock.saveSettings).not.toHaveBeenCalled();
    expect(document.activeElement?.getAttribute("data-grip")).toBe("needs_reply");
    expect(pressKey(first.element, "ArrowDown", { ctrlKey: true }).defaultPrevented).toBe(false);
    await flushPromises();
    expect(order(store)).toEqual(SECTION_ORDER);
    expect(backendMock.saveSettings).not.toHaveBeenCalled();
    (last.element as HTMLButtonElement).focus();
    expect(pressKey(last.element, "ArrowDown").defaultPrevented).toBe(true);
    await flushPromises();
    expect(order(store)).toEqual(SECTION_ORDER);
    expect(backendMock.saveSettings).not.toHaveBeenCalled();
    expect(document.activeElement?.getAttribute("data-grip")).toBe("merging");
  });

  it("puts the handle first in the row, then the name, then the switch", async () => {
    const { wrapper } = await setup();
    const row = wrapper.findAll(".option").find((option) =>
      option.text().includes("Needs action"),
    );
    if (row === undefined) throw new Error("missing row");
    const grip = row.get(".sortable__grip");
    expect(grip.classes()).toContain("-mx-1");
    expect(grip.find("svg").exists()).toBe(true);
    expect(grip.attributes("data-grip")).toBe("needs_action");
    expect(grip.attributes("aria-label")).toBe("Move Needs action");
    expect(grip.attributes("aria-keyshortcuts")).toBe("ArrowUp ArrowDown");
    expect(grip.attributes("tabindex")).toBe("0");
    const parts = Array.from(row.element.querySelectorAll("button, .option__name"));
    expect(
      parts.map((part) => {
        if (part.classList.contains("option__name")) return "name";
        if (part.getAttribute("data-grip") !== null) return "grip";
        if (part.getAttribute("role") === "switch") return "switch";
        return "other";
      }),
    ).toEqual(["grip", "name", "switch"]);
  });

  it("hides a section and resetting keeps the switches alone", async () => {
    const { wrapper, store } = await setup();
    const team = wrapper.get('button[aria-label="Show Needs your teams\' review"]');
    await team.trigger("click");
    await flushPromises();
    expect(store.settings.sections.find((item) => item.section === "team_review")?.visible).toBe(
      false,
    );
    const handle = wrapper.get('button[data-grip="merging"]');
    (handle.element as HTMLButtonElement).focus();
    pressKey(handle.element, "ArrowUp");
    await flushPromises();
    expect(order(store).slice(-3)).toEqual(["waiting", "merging", "drafts"]);
    expect(store.settings.sections.find((item) => item.section === "team_review")?.visible).toBe(
      false,
    );
    const reset = resetButton();
    reset.focus();
    reset.click();
    await flushPromises();
    expect(order(store)).toEqual(SECTION_ORDER);
    expect(store.settings.sections.find((item) => item.section === "team_review")?.visible).toBe(
      false,
    );
    expect(document.activeElement?.getAttribute("data-grip")).toBe(SECTION_ORDER[0]);
    expect(wrapper.text()).toContain("Sections are back in the usual order");
  });

  it("leaves the focus alone when the click on the reset didn't focus it, as on macOS", async () => {
    const { store } = await setup({
      sections: [...SECTION_ORDER].reverse().map((section) => ({ section, visible: true })),
    });
    resetButton().click();
    await flushPromises();
    expect(order(store)).toEqual(SECTION_ORDER);
    expect(document.activeElement).toBe(document.body);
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

  it("shows the menu options only while the icon is on", async () => {
    const { wrapper } = await setup();
    expect(wrapper.findAll(".option--part")).toHaveLength(4);
    expect(wrapper.text()).toContain("Show at most");
    await wrapper.get('button[aria-label="Icon in the menu bar"]').trigger("click");
    await flushPromises();
    expect(wrapper.findAll(".option--part")).toHaveLength(0);
    expect(wrapper.text()).not.toContain("Show at most");
    await wrapper.get('button[aria-label="Icon in the menu bar"]').trigger("click");
    await flushPromises();
    expect(wrapper.findAll(".option--part")).toHaveLength(4);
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
