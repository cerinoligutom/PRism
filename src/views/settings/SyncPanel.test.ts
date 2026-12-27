import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { nextTick } from "vue";
import { defineComponent, h } from "vue";
import { createMemoryHistory, createRouter } from "vue-router";
import { WifiOff } from "@lucide/vue";

import type { Account, Settings, SyncStatus } from "@/api/types";
import { SECTION_ORDER } from "@/lib/sections";
import { useAccountsStore } from "@/stores/accounts";
import { useSettingsStore } from "@/stores/settings";
import { useSyncStore } from "@/stores/sync";
import AccountsPanel from "./AccountsPanel.vue";
import SyncPanel from "./SyncPanel.vue";

const backendMock = vi.hoisted(() => ({
  saveSettings: vi.fn<(settings: Settings) => Promise<Settings>>(),
  githubAccessUrl: vi.fn<() => Promise<string>>(),
  openUrl: vi.fn<(url: string) => Promise<void>>(),
  syncNow: vi.fn<() => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const ACCOUNTS: Account[] = [
  { id: 1, login: "ada", label: "Personal", avatar_url: null, scopes: [] },
  { id: 2, login: "ada-l", label: "Private", avatar_url: null, scopes: [] },
];

const SETTINGS: Settings = {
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

function status(overrides: Partial<SyncStatus> = {}): SyncStatus {
  const now = Math.floor(Date.now() / 1000);
  return {
    account_id: 1,
    phase: "waiting",
    last_synced_at: now - 20,
    next_sync_at: now + 40,
    progress: null,
    problem: null,
    unreadable: [],
    budget: { limit: 5000, remaining: 4702, resets_at: now + 3600 },
    ...overrides,
  };
}

async function setup(statuses: SyncStatus[]) {
  const pinia = createPinia();
  setActivePinia(pinia);
  useAccountsStore().accounts = ACCOUNTS;
  useSettingsStore().settings = SETTINGS;
  useSettingsStore().loaded = true;
  useSyncStore().statuses = statuses;
  const Empty = defineComponent({ render: () => h("div") });
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/settings/:panel", component: Empty },
    ],
  });
  await router.push("/settings/sync");
  await router.isReady();
  const wrapper = mount(SyncPanel, { global: { plugins: [pinia, router] } });
  mounted.push(wrapper);
  await flushPromises();
  return { wrapper, sync: useSyncStore(), pinia, router };
}

const mounted: Array<ReturnType<typeof mount>> = [];

describe("SyncPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.saveSettings.mockImplementation(async (next) => next);
    backendMock.githubAccessUrl.mockResolvedValue(
      "https://github.com/settings/applications",
    );
    backendMock.openUrl.mockResolvedValue(undefined);
    backendMock.syncNow.mockResolvedValue(undefined);
  });

  afterEach(() => {
    for (const wrapper of mounted.splice(0)) wrapper.unmount();
    vi.useRealTimers();
  });

  it("shows each account under Last sync with its sync state, sign in again and allowance", async () => {
    const { wrapper } = await setup([
      status(),
      status({
        account_id: 2,
        last_synced_at: null,
        next_sync_at: null,
        problem: "signed_out",
        budget: { limit: 5000, remaining: 400, resets_at: Math.floor(Date.now() / 1000) },
      }),
    ]);
    expect(wrapper.text()).toContain("Last sync");
    expect(wrapper.text()).not.toContain("Now");
    expect(wrapper.text()).toContain("Synced 20s ago, again in 40s");
    expect(wrapper.text()).toContain("GitHub doesn't accept ada-l's sign-in any more.");
    expect(wrapper.text()).toContain("Sign in again");
    expect(wrapper.text()).toContain("4,702 of the 5,000 points");
    expect(wrapper.find(".progress__bar--ok").exists()).toBe(true);
    expect(wrapper.find(".progress__bar--warning").exists()).toBe(true);
  });

  it("uses the sync problem table for an account's icon and tone", async () => {
    const { wrapper } = await setup([status({ problem: "offline" })]);
    const line = wrapper.get(".account-line__line");
    expect(line.classes()).toContain("account-line__line--warning");
    expect(wrapper.findComponent(WifiOff).exists()).toBe(true);
  });

  it("shows a signed-out account the same in Accounts and Sync", async () => {
    const { wrapper: syncWrapper, pinia, router } = await setup([
      status({ problem: "signed_out" }),
    ]);
    const accountsWrapper = mount(AccountsPanel, {
      global: { plugins: [pinia, router] },
      attachTo: document.body,
    });
    mounted.push(accountsWrapper);
    await flushPromises();
    const line = (root: VueWrapper) => {
      const row = root.get(".account-line");
      return {
        name: row.get(".account-line__name").text(),
        text: row.get(".account-line__line").text(),
        tone: row.get(".account-line__line").classes().filter((name) => name.startsWith("account-line__line--")),
        icon: row
          .get(".account-line__line svg")
          .classes()
          .filter((name) => name === "lucide-shield-alert"),
      };
    };
    const expected = {
      name: "Personal ada",
      text: "GitHub doesn't accept ada's sign-in any more.",
      tone: ["account-line__line--danger"],
      icon: ["lucide-shield-alert"],
    };
    expect(line(syncWrapper)).toEqual(expected);
    expect(line(accountsWrapper)).toEqual(expected);
  });

  it("updates the countdown every second", async () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date(2_000_000 * 1000));
    const { wrapper } = await setup([
      status({ last_synced_at: 2_000_000 - 20, next_sync_at: 2_000_000 + 40 }),
    ]);
    expect(wrapper.text()).toContain("Synced 20s ago, again in 40s");
    vi.advanceTimersByTime(1000);
    await nextTick();
    expect(wrapper.text()).toContain("Synced 21s ago, again in 39s");
  });

  it("omits the allowance until it is known and shows progress while loading", async () => {
    const { wrapper } = await setup([
      status({
        phase: "syncing",
        progress: { done: 40, total: 120 },
        budget: null,
      }),
    ]);
    expect(wrapper.text()).toContain("Loading 40 of 120");
    expect(wrapper.find(".allowance").exists()).toBe(false);
  });

  it("names unreadable pull requests and opens the access page", async () => {
    const { wrapper } = await setup([
      status({ unreadable: ["acme/secret#12", "acme/secret#40"] }),
    ]);
    expect(wrapper.text()).toContain(
      "GitHub won't let PRism read acme/secret #12 and acme/secret #40.",
    );
    const button = wrapper.findAll("button").find((item) =>
      item.text().includes("Review access on GitHub"),
    );
    await button?.trigger("click");
    await flushPromises();
    expect(backendMock.openUrl).toHaveBeenCalledWith(
      "https://github.com/settings/applications",
    );
  });

  it("asks for a sync now", async () => {
    const { wrapper } = await setup([status()]);
    const button = wrapper.findAll("button").find((item) =>
      item.text().includes("Sync now"),
    );
    await button?.trigger("click");
    expect(backendMock.syncNow).toHaveBeenCalledOnce();
  });

  it("stops Sync now and turns its icon while a sync runs", async () => {
    const { wrapper } = await setup([status({ phase: "syncing" })]);
    const button = wrapper.findAll("button").find((item) =>
      item.text().includes("Sync now"),
    );
    expect(button?.attributes("aria-disabled")).toBe("true");
    expect(button?.attributes("aria-busy")).toBe("true");
    expect(button?.find(".icon--spin").exists()).toBe(true);
  });
});
