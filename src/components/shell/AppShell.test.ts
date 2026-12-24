import { defineComponent, h, nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type {
  Account,
  Inbox,
  OpenPullRequest,
  Settings,
  SyncStatus,
} from "@/api/types";
import { makeTestRow } from "@/lib/testFixtures";
import { SECTION_ORDER } from "@/lib/sections";

const handlers = vi.hoisted(() => new Map<string, (payload: unknown) => void>());

const backendMock = vi.hoisted(() => ({
  getInbox: vi.fn<() => Promise<Inbox>>(),
  getSyncStatus: vi.fn<() => Promise<SyncStatus[]>>(),
  listAccounts: vi.fn<() => Promise<Account[]>>(),
  getSettings: vi.fn<() => Promise<Settings>>(),
  takeOpenRequest: vi.fn<() => Promise<OpenPullRequest | null>>(),
  on: vi.fn<(name: string, handler: (payload: unknown) => void) => () => void>(),
  markSeen: vi.fn(),
  markAllSeen: vi.fn(),
  markDone: vi.fn(),
  undoDone: vi.fn(),
  archive: vi.fn(),
  unarchive: vi.fn(),
  syncNow: vi.fn(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import AppShell from "./AppShell.vue";

const Empty = defineComponent({ render: () => h("div") });

function settings(): Settings {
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

describe("AppShell", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    handlers.clear();
    document.body.innerHTML = "";
    document.title = "PRism";
    document.documentElement.dataset.theme = "dark";
    window.localStorage.clear();
    backendMock.getInbox.mockResolvedValue({
      revision: 1,
      rows: [makeTestRow({ key: { account_id: 1, id: "PR_1" }, is_new: true })],
      new_count: 4,
    });
    backendMock.getSyncStatus.mockResolvedValue([]);
    backendMock.listAccounts.mockResolvedValue([]);
    backendMock.getSettings.mockResolvedValue(settings());
    backendMock.takeOpenRequest.mockResolvedValue(null);
    backendMock.on.mockImplementation((name, handler) => {
      handlers.set(name, handler);
      return () => undefined;
    });
  });

  it("opens the pull request the window was asked for and updates the title", async () => {
    backendMock.takeOpenRequest.mockResolvedValue({
      pull_request: { account_id: 1, id: "PR_1" },
      ask: "reply-1",
    });
    const pinia = createPinia();
    setActivePinia(pinia);
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: "/", component: Empty },
        { path: "/list/:name", component: Empty },
      ],
    });
    await router.push("/");
    await router.isReady();
    const wrapper = mount(AppShell, {
      attachTo: document.body,
      global: { plugins: [pinia, router] },
    });
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_1");
    expect(router.currentRoute.value.query.ask).toBe("reply-1");
    expect(document.title).toBe("(4) PRism");
    expect(handlers.has("inbox-changed")).toBe(true);
    expect(handlers.has("sync-changed")).toBe(true);
    expect(handlers.has("open-pull-request")).toBe(true);
    wrapper.unmount();
  });

  it("opens a pull request when open-pull-request arrives", async () => {
    const pinia = createPinia();
    setActivePinia(pinia);
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [{ path: "/", component: Empty }],
    });
    await router.push("/");
    await router.isReady();
    const wrapper = mount(AppShell, {
      attachTo: document.body,
      global: { plugins: [pinia, router] },
    });
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    handlers.get("open-pull-request")?.({
      pull_request: { account_id: 2, id: "PR_2" },
      ask: null,
    });
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.pr).toBe("2:PR_2");
    expect(router.currentRoute.value.query.ask).toBeUndefined();
    wrapper.unmount();
  });
});
