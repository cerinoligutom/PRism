import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h, nextTick } from "vue";
import { createMemoryHistory, createRouter } from "vue-router";

import type {
  Account,
  AppInfo,
  Inbox,
  OpenPullRequest,
  Settings,
  SyncStatus,
} from "@/api/types";
import { SECTION_ORDER } from "@/lib/sections";
import { makeTestRow } from "@/lib/testFixtures";
import { useAccountsStore } from "@/stores/accounts";
import AppShell from "./AppShell.vue";

const handlers = vi.hoisted(() => new Map<string, (payload: unknown) => void>());

const backendMock = vi.hoisted(() => ({
  getInbox: vi.fn<() => Promise<Inbox>>(),
  getSyncStatus: vi.fn<() => Promise<SyncStatus[]>>(),
  listAccounts: vi.fn<() => Promise<Account[]>>(),
  getSettings: vi.fn<() => Promise<Settings>>(),
  saveSettings: vi.fn<(settings: Settings) => Promise<Settings>>(),
  getAppInfo: vi.fn<() => Promise<AppInfo>>(),
  pageReady: vi.fn<() => Promise<OpenPullRequest | null>>(),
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

const entriesSinceCurrent = vi.hoisted(() =>
  vi.fn<
    (lastSeen: string | null, current: string) => import("@/lib/changelog").ChangelogEntry[]
  >(),
);

vi.mock("@/lib/changelog", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/lib/changelog")>();
  return {
    ...actual,
    entriesSinceCurrent,
  };
});

const ADA: Account = {
  id: 1,
  login: "ada",
  label: "Personal",
  avatar_url: null,
  scopes: [],
};

const INFO: AppInfo = {
  version: "2.1.0",
  commit: "abc1234",
  built_at: "2026-12-24T09:00:00Z",
  os: "macos",
  arch: "arm64",
};

const Empty = defineComponent({ render: () => h("div") });
const mounted: Array<ReturnType<typeof mount>> = [];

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
    last_seen_version: "2.0.0",
    ...overrides,
  };
}

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

async function setup(
  options: {
    accounts?: Account[];
    settings?: Settings;
    inbox?: Inbox;
    inboxPromise?: Promise<Inbox>;
    inboxError?: boolean;
    pendingOpen?: OpenPullRequest | null;
    path?: string;
  } = {},
) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const accountsStore = useAccountsStore();
  backendMock.listAccounts.mockResolvedValue(options.accounts ?? [ADA]);
  if (options.inboxError === true) {
    backendMock.getInbox.mockRejectedValueOnce(new Error("offline"));
  } else if (options.inboxPromise !== undefined) {
    backendMock.getInbox.mockReturnValue(options.inboxPromise);
  } else {
    backendMock.getInbox.mockResolvedValue(
      options.inbox ?? { revision: 1, rows: [], new_count: 0 },
    );
  }
  backendMock.getSyncStatus.mockResolvedValue([]);
  backendMock.getSettings.mockResolvedValue(options.settings ?? settings());
  backendMock.saveSettings.mockImplementation(async (next) => next);
  backendMock.getAppInfo.mockResolvedValue(INFO);
  backendMock.pageReady.mockResolvedValue(options.pendingOpen ?? null);
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: Empty },
      { path: "/welcome", component: Empty },
      { path: "/activity", component: Empty },
      { path: "/list/:name", component: Empty },
      { path: "/settings/:panel?", component: Empty },
    ],
  });
  await router.push(options.path ?? "/");
  await router.isReady();
  const wrapper = mount(AppShell, {
    global: { plugins: [pinia, router] },
    attachTo: document.body,
  });
  mounted.push(wrapper);
  await flushPromises();
  await settle();
  return { wrapper, router, accounts: accountsStore };
}

describe("AppShell", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    handlers.clear();
    document.body.innerHTML = "";
    document.title = "PRism";
    document.documentElement.dataset.theme = "dark";
    window.localStorage.clear();
    backendMock.on.mockImplementation((name, handler) => {
      handlers.set(name, handler);
      return () => undefined;
    });
    entriesSinceCurrent.mockReturnValue([]);
  });

  afterEach(() => {
    for (const wrapper of mounted.splice(0)) wrapper.unmount();
    document.body.innerHTML = "";
    Reflect.deleteProperty(document, "fonts");
  });

  it("opens the pull request the window was asked for and updates the title", async () => {
    const { router } = await setup({
      inbox: {
        revision: 1,
        rows: [makeTestRow({ key: { account_id: 1, id: "PR_1" }, is_new: true })],
        new_count: 4,
      },
      pendingOpen: {
        pull_request: { account_id: 1, id: "PR_1" },
        ask: "reply-1",
      },
    });
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_1");
    expect(router.currentRoute.value.query.ask).toBe("reply-1");
    expect(document.title).toBe("(4) PRism");
    expect(handlers.has("inbox-changed")).toBe(true);
    expect(handlers.has("sync-changed")).toBe(true);
    expect(handlers.has("open-pull-request")).toBe(true);
  });

  it("opens a pull request when open-pull-request arrives", async () => {
    const { router } = await setup();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    handlers.get("open-pull-request")?.({
      pull_request: { account_id: 2, id: "PR_2" },
      ask: null,
    });
    await settle();
    await nextTick();
    expect(router.currentRoute.value.query.pr).toBe("2:PR_2");
    expect(router.currentRoute.value.query.ask).toBeUndefined();
  });

  it("leaves the settings to show a pull request from a link or a notification", async () => {
    const { router } = await setup({ path: "/settings/about" });
    handlers.get("open-pull-request")?.({
      pull_request: { account_id: 2, id: "PR_2" },
      ask: "reply-1",
    });
    await settle();
    await nextTick();
    expect(router.currentRoute.value.fullPath).toBe("/?pr=2:PR_2&ask=reply-1");
  });

  it("opens What's new once and saves the version when it closes", async () => {
    entriesSinceCurrent.mockReturnValue([
      { version: "2.1.0", date: "2026-12-24", body: "### Added\n\n- Faster sync." },
    ]);
    await setup();
    expect(entriesSinceCurrent).toHaveBeenCalledWith("2.0.0", "2.1.0");
    expect(document.body.textContent).toContain("What's new in 2.1.0");
    expect(backendMock.saveSettings).not.toHaveBeenCalled();
    const close = document.querySelector<HTMLButtonElement>(".dialog__foot button");
    close?.click();
    await flushPromises();
    expect(backendMock.saveSettings).toHaveBeenCalledWith(
      expect.objectContaining({ last_seen_version: "2.1.0" }),
    );
  });

  it("saves the version without a dialog when nothing is new", async () => {
    await setup();
    expect(document.querySelector(".dialog")).toBeNull();
    expect(backendMock.saveSettings).toHaveBeenCalledWith(
      expect.objectContaining({ last_seen_version: "2.1.0" }),
    );
  });

  it("saves the version without a dialog on a first start", async () => {
    await setup({ settings: settings({ last_seen_version: null }) });
    expect(document.querySelector(".dialog")).toBeNull();
    expect(backendMock.saveSettings).toHaveBeenCalledWith(
      expect.objectContaining({ last_seen_version: "2.1.0" }),
    );
  });

  it("shows no sidebar on welcome", async () => {
    const { wrapper, router } = await setup({ accounts: [], path: "/welcome" });
    expect(router.currentRoute.value.path).toBe("/welcome");
    expect(wrapper.find("nav.sidebar").exists()).toBe(false);
    expect(wrapper.find(".shell--welcome").exists()).toBe(true);
    expect(backendMock.getAppInfo).not.toHaveBeenCalled();
  });

  it("moves between welcome and inbox when the first account appears or the last goes", async () => {
    const { router, accounts } = await setup({ accounts: [], path: "/welcome" });
    expect(router.currentRoute.value.path).toBe("/welcome");
    accounts.accounts = [ADA];
    await flushPromises();
    expect(router.currentRoute.value.path).toBe("/");
    accounts.accounts = [];
    await flushPromises();
    expect(router.currentRoute.value.path).toBe("/welcome");
  });

  it("waits for the inbox before telling the app the page is ready", async () => {
    let resolveInbox: (inbox: Inbox) => void = () => undefined;
    const pending = new Promise<Inbox>((resolve) => {
      resolveInbox = resolve;
    });
    await setup({ inboxPromise: pending });

    expect(handlers.has("open-pull-request")).toBe(true);
    expect(backendMock.pageReady).not.toHaveBeenCalled();

    resolveInbox({ revision: 1, rows: [], new_count: 0 });
    await flushPromises();
    await settle();
    expect(backendMock.pageReady).toHaveBeenCalledOnce();
  });

  it("waits for its own font before telling the app the page is ready", async () => {
    let finishLoading: () => void = () => undefined;
    const loading = new Promise<void>((resolve) => {
      finishLoading = resolve;
    });
    const fonts = { load: () => loading };
    Object.defineProperty(document, "fonts", { configurable: true, value: fonts });
    await setup();
    expect(backendMock.pageReady).not.toHaveBeenCalled();

    finishLoading();
    await flushPromises();
    await settle();
    expect(backendMock.pageReady).toHaveBeenCalledOnce();
  });

  it("tells the app the page is ready after the inbox has failed", async () => {
    await setup({ inboxError: true });

    expect(backendMock.getInbox).toHaveBeenCalledOnce();
    expect(backendMock.pageReady).toHaveBeenCalledOnce();
  });
});
