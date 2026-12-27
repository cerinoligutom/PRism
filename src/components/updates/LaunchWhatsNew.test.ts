import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Account, AppInfo, Settings } from "@/api/types";
import { SECTION_ORDER } from "@/lib/sections";
import { useAccountsStore } from "@/stores/accounts";
import { useSettingsStore } from "@/stores/settings";
import LaunchWhatsNew from "./LaunchWhatsNew.vue";

const backendMock = vi.hoisted(() => ({
  getAppInfo: vi.fn<() => Promise<AppInfo>>(),
  saveSettings: vi.fn<(settings: Settings) => Promise<Settings>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const ADA: Account = {
  id: 1,
  login: "ada",
  label: "Personal",
  avatar_url: null,
  scopes: [],
};

const INFO: AppInfo = {
  version: "2.0.0",
  commit: "abc1234",
  built_at: "2026-12-24T09:00:00Z",
  os: "macos",
  arch: "arm64",
};

function settings(lastSeen: string | null): Settings {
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
    last_seen_version: lastSeen,
  };
}

function setup(options: { accounts?: Account[]; lastSeen?: string | null } = {}) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const accounts = useAccountsStore();
  accounts.accounts = options.accounts ?? [ADA];
  accounts.loaded = true;
  const settingsStore = useSettingsStore();
  settingsStore.settings = settings(
    options.lastSeen === undefined ? "1.9.0" : options.lastSeen,
  );
  settingsStore.loaded = true;
  const wrapper = mount(LaunchWhatsNew, {
    global: { plugins: [pinia] },
    attachTo: document.body,
  });
  return { wrapper, accounts, settings: settingsStore };
}

const mounted: Array<ReturnType<typeof mount>> = [];

function mountLaunch(options: { accounts?: Account[]; lastSeen?: string | null } = {}) {
  const result = setup(options);
  mounted.push(result.wrapper);
  return result;
}

describe("LaunchWhatsNew", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    document.body.innerHTML = "";
    backendMock.getAppInfo.mockResolvedValue(INFO);
    backendMock.saveSettings.mockImplementation(async (next) => next);
  });

  afterEach(() => {
    for (const wrapper of mounted.splice(0)) wrapper.unmount();
    document.body.innerHTML = "";
  });

  it("shows the first start of 2.0.0 from the real changelog", async () => {
    mountLaunch();
    await flushPromises();
    expect(document.body.textContent).toContain("What's new in 2.0.0");
    expect(document.body.textContent).toContain("The inbox.");
    expect(backendMock.saveSettings).not.toHaveBeenCalled();
    const close = document.querySelector<HTMLButtonElement>(".dialog__foot button");
    close?.click();
    await flushPromises();
    expect(backendMock.saveSettings).toHaveBeenCalledWith(
      expect.objectContaining({ last_seen_version: "2.0.0" }),
    );
  });

  it("lets the keyboard reach and scroll the notes", async () => {
    mountLaunch();
    await flushPromises();
    const notes = document.querySelector('[role="region"][tabindex="0"]');
    expect(notes?.getAttribute("aria-label")).toBe("What's new in 2.0.0");
  });

  it("waits for an account before deciding", async () => {
    const { accounts } = mountLaunch({ accounts: [] });
    await flushPromises();
    expect(backendMock.getAppInfo).not.toHaveBeenCalled();
    accounts.accounts = [ADA];
    await flushPromises();
    expect(document.body.textContent).toContain("What's new in 2.0.0");
  });

  it("saves the version without a dialog on a first start", async () => {
    mountLaunch({ lastSeen: null });
    await flushPromises();
    expect(document.querySelector(".dialog")).toBeNull();
    expect(backendMock.saveSettings).toHaveBeenCalledWith(
      expect.objectContaining({ last_seen_version: "2.0.0" }),
    );
  });
});
