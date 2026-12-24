import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Settings } from "@/api/types";
import { SECTION_ORDER } from "@/lib/sections";
import { useSettingsStore } from "@/stores/settings";
import InboxPanel from "./InboxPanel.vue";

const backendMock = vi.hoisted(() => ({
  saveSettings: vi.fn<(settings: Settings) => Promise<Settings>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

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

const mounted: Array<{ unmount: () => void }> = [];

describe("InboxPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    backendMock.saveSettings.mockImplementation(async (next) => next);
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

  it("does not move the first up or the last down", async () => {
    const { wrapper, store } = await setup();
    const first = wrapper.get('button[data-section="needs_reply"][data-dir="up"]');
    expect(first.attributes("aria-disabled")).toBe("true");
    await first.trigger("click");
    expect(order(store)).toEqual(SECTION_ORDER);
    const last = wrapper.get('button[data-section="merging"][data-dir="down"]');
    expect(last.attributes("aria-disabled")).toBe("true");
    await last.trigger("click");
    expect(order(store)).toEqual(SECTION_ORDER);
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
});
