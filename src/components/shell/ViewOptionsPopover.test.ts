import { nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Settings } from "@/api/types";
import { SECTION_ORDER } from "@/lib/sections";

const backendMock = vi.hoisted(() => ({
  saveSettings: vi.fn<(settings: Settings) => Promise<Settings>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useAppearanceStore } from "@/stores/appearance";
import { useSettingsStore } from "@/stores/settings";
import ViewOptionsPopover from "./ViewOptionsPopover.vue";

function defaultSettings(): Settings {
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
  };
}

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

function bodyButton(text: string): HTMLButtonElement {
  const found = Array.from(document.body.querySelectorAll("button")).find(
    (button) => button.textContent?.trim() === text,
  );
  if (found === undefined) throw new Error(`no button ${text}`);
  return found;
}

function popoverRows(): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>(".view-popover__row"));
}

function layoutRows(): void {
  for (const row of popoverRows()) {
    const indexOf = (): number => popoverRows().indexOf(row);
    Object.defineProperty(row, "offsetTop", {
      configurable: true,
      get: () => indexOf() * 53,
    });
    Object.defineProperty(row, "offsetHeight", { configurable: true, get: () => 52 });
    row.getBoundingClientRect = () => {
      const transform = /translateY\((-?[\d.]+)px\)/.exec(row.style.transform)?.[1];
      const shift = transform === undefined ? 0 : Number(transform);
      return new DOMRect(0, indexOf() * 53 + shift, 264, 52);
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

async function drag(row: HTMLElement, fromY: number, toY: number): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 20));
  row.dispatchEvent(pointer("pointerdown", { clientY: fromY }));
  window.dispatchEvent(pointer("pointermove", { clientY: toY }));
  window.dispatchEvent(pointer("pointerup", { clientY: toY }));
}

function pressKey(element: Element, key: string): KeyboardEvent {
  const event = new KeyboardEvent("keydown", {
    key,
    bubbles: true,
    cancelable: true,
  });
  element.dispatchEvent(event);
  return event;
}

async function openPopover(showSections = true, overrides: Partial<Settings> = {}) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const settings = useSettingsStore();
  settings.settings = { ...defaultSettings(), ...overrides };
  settings.loaded = true;
  const appearance = useAppearanceStore();
  appearance.density = "comfortable";
  const wrapper = mount(ViewOptionsPopover, {
    props: { showSections },
    attachTo: document.body,
    global: { plugins: [pinia] },
  });
  await wrapper.get('button[aria-label="View options"]').trigger("click");
  await nextTick();
  await settle();
  await new Promise((resolve) => setTimeout(resolve, 1));
  layoutRows();
  return { wrapper, settings, appearance };
}

describe("ViewOptionsPopover", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    // The fixed clock makes Vue take a pointer event for a repeat of its listener.
    vi.useRealTimers();
    document.body.innerHTML = "";
    backendMock.saveSettings.mockImplementation(async (settings) => settings);
  });

  afterEach(() => {
    vi.restoreAllMocks();
    document.body.innerHTML = "";
    document.documentElement.classList.remove("is-grabbing");
  });

  it("changes the density", async () => {
    const { wrapper, appearance } = await openPopover();
    bodyButton("Compact").click();
    await nextTick();
    expect(appearance.density).toBe("compact");
    expect(document.documentElement.dataset.density).toBe("compact");
    wrapper.unmount();
  });

  it("hides the sections controls when asked", async () => {
    const { wrapper } = await openPopover(false);
    expect(document.body.textContent).not.toContain("Sections");
    wrapper.unmount();
  });

  it("puts the handle first in each row, then the name, then the switch", async () => {
    const { wrapper } = await openPopover();
    const rows = popoverRows();
    expect(rows).toHaveLength(8);
    for (const row of rows) {
      const parts = Array.from(row.querySelectorAll("button, .view-popover__name"));
      expect(
        parts.map((part) => {
          if (part.classList.contains("view-popover__name")) return "name";
          if (part.getAttribute("data-grip") !== null) return "grip";
          if (part.getAttribute("role") === "switch") return "switch";
          return "other";
        }),
      ).toEqual(["grip", "name", "switch"]);
      expect(row.querySelectorAll("button")).toHaveLength(2);
      const grip = row.querySelector<HTMLElement>("[data-grip]");
      expect(grip?.getAttribute("aria-label")).toMatch(/^Move /);
      expect(grip?.getAttribute("aria-keyshortcuts")).toBe("ArrowUp ArrowDown");
    }
    wrapper.unmount();
  });

  it("drags sections, saves once and leaves the focus alone", async () => {
    const { wrapper, settings } = await openPopover(true, {
      sections: SECTION_ORDER.map((section) => ({
        section,
        visible: section !== "drafts",
      })),
    });
    const row = popoverRows()[6];
    if (row === undefined) throw new Error("missing row");
    const focused = document.activeElement;
    await drag(row, 100, 60);
    await nextTick();
    await settle();
    expect(backendMock.saveSettings).toHaveBeenCalledOnce();
    expect(settings.settings.sections.map((item) => item.section)).toEqual([
      "needs_reply",
      "needs_review",
      "needs_action",
      "ready_to_merge",
      "team_review",
      "drafts",
      "waiting",
      "merging",
    ]);
    expect(
      settings.settings.sections.find((item) => item.section === "drafts")?.visible,
    ).toBe(false);
    expect(
      settings.settings.sections
        .filter((item) => item.section !== "drafts")
        .every((item) => item.visible),
    ).toBe(true);
    expect(document.activeElement).toBe(focused);
    expect(document.body.textContent).toContain("Your drafts is now sixth of 8");
    wrapper.unmount();
  });

  it("moves sections with the arrow keys on the handle, glides and announces the position", async () => {
    const animate = vi
      .spyOn(HTMLElement.prototype, "animate")
      .mockReturnValue({} as Animation);
    const { wrapper, settings } = await openPopover();
    const handle = document.body.querySelector<HTMLButtonElement>(
      'button[data-grip="drafts"]',
    );
    if (handle === null) throw new Error("missing handle");
    handle.focus();
    const event = pressKey(handle, "ArrowUp");
    await nextTick();
    await settle();
    expect(event.defaultPrevented).toBe(true);
    expect(backendMock.saveSettings).toHaveBeenCalledOnce();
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
    expect(settings.settings.sections.map((item) => item.section)).toEqual([
      "needs_reply",
      "needs_review",
      "needs_action",
      "ready_to_merge",
      "team_review",
      "drafts",
      "waiting",
      "merging",
    ]);
    expect(settings.settings.sections.every((item) => item.visible)).toBe(true);
    expect(document.activeElement?.getAttribute("data-grip")).toBe("drafts");
    expect(document.body.textContent).toContain("Your drafts is now sixth of 8");
    const first = document.body.querySelector<HTMLButtonElement>(
      'button[data-grip="needs_reply"]',
    );
    if (first === null) throw new Error("missing first handle");
    first.focus();
    expect(pressKey(first, "ArrowUp").defaultPrevented).toBe(true);
    await nextTick();
    await settle();
    expect(backendMock.saveSettings).toHaveBeenCalledOnce();
    expect(animate).toHaveBeenCalledTimes(2);
    expect(document.activeElement?.getAttribute("data-grip")).toBe("needs_reply");
    wrapper.unmount();
  });

  it("hides a section and saves visibility", async () => {
    const { wrapper, settings } = await openPopover();
    const toggle = document.body.querySelector<HTMLElement>(
      'button[aria-label="Show Your drafts"]',
    );
    expect(toggle).not.toBeNull();
    toggle?.click();
    await nextTick();
    await settle();
    expect(
      settings.settings.sections.find((item) => item.section === "drafts")?.visible,
    ).toBe(false);
    wrapper.unmount();
  });
});
