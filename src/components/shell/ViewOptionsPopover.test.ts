import { nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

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

async function openPopover(showSections = true) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const settings = useSettingsStore();
  settings.settings = defaultSettings();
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
  return { wrapper, settings, appearance };
}

describe("ViewOptionsPopover", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    document.body.innerHTML = "";
    backendMock.saveSettings.mockImplementation(async (settings) => settings);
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

  it("uses the same controls in the order name, up, down and switch", async () => {
    const { wrapper } = await openPopover();
    const row = document.body.querySelector<HTMLElement>(".view-popover__row");
    expect(row?.querySelector(".prism-checkbox")).toBeNull();
    const name = row?.querySelector(".view-popover__name")?.textContent ?? "";
    const controls = row?.querySelector(".section-controls");
    const buttons = Array.from(controls?.querySelectorAll("button") ?? []);
    expect(name.length).toBeGreaterThan(0);
    expect(
      buttons.map(
        (button) => button.getAttribute("data-dir") ?? button.getAttribute("role"),
      ),
    ).toEqual(["up", "down", "switch"]);
    expect(
      row?.innerHTML.indexOf("view-popover__name") ?? -1,
    ).toBeLessThan(row?.innerHTML.indexOf("section-controls") ?? -1);
    wrapper.unmount();
  });

  it("moves sections, saves the order and keeps the focus on the pressed arrow", async () => {
    const { wrapper, settings } = await openPopover();
    const moveUp = document.body.querySelector<HTMLButtonElement>(
      'button[aria-label="Move Your drafts up"]',
    );
    expect(moveUp).not.toBeNull();
    moveUp?.focus();
    moveUp?.click();
    await nextTick();
    await settle();
    expect(backendMock.saveSettings).toHaveBeenCalled();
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
    expect(document.activeElement?.getAttribute("data-section")).toBe("drafts");
    expect(document.activeElement?.getAttribute("data-dir")).toBe("up");
    expect(document.body.textContent).toContain("Your drafts is now sixth of 8");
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
