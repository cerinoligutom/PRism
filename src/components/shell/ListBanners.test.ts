import { defineComponent, h } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Account, SyncStatus } from "@/api/types";
import { formatClock } from "@/lib/format";
import { syncProblemSentence } from "@/lib/syncText";

const backendMock = vi.hoisted(() => ({
  githubAccessUrl: vi.fn<() => Promise<string>>(),
  openUrl: vi.fn<(url: string) => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useAccountsStore } from "@/stores/accounts";
import { useSyncStore } from "@/stores/sync";
import ListBanners from "./ListBanners.vue";

const Empty = defineComponent({ render: () => h("div") });

function status(overrides: Partial<SyncStatus> = {}): SyncStatus {
  return {
    account_id: 1,
    phase: "waiting",
    last_synced_at: 1_000_000,
    next_sync_at: 1_000_060,
    progress: null,
    problem: null,
    unreadable: [],
    budget: null,
    ...overrides,
  };
}

const ACCOUNT: Account = {
  id: 1,
  login: "ada",
  label: "Personal",
  avatar_url: null,
  scopes: [],
};

async function setup(
  statuses: SyncStatus[],
  unreadable: string[] = [],
  accountList: Account[] = [ACCOUNT],
) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const sync = useSyncStore();
  const accounts = useAccountsStore();
  accounts.accounts = accountList;
  sync.statuses = statuses.map((entry) => ({ ...entry, unreadable }));
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: Empty },
      { path: "/settings/accounts", component: Empty },
    ],
  });
  await router.push("/");
  await router.isReady();
  const wrapper = mount(ListBanners, { global: { plugins: [pinia, router] } });
  return { wrapper, sync };
}

describe("ListBanners", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.githubAccessUrl.mockResolvedValue("https://github.com/settings/applications");
    backendMock.openUrl.mockResolvedValue(undefined);
  });

  it("shows nothing when there is no problem or unreadable pull request", async () => {
    const { wrapper } = await setup([status()]);
    expect(wrapper.find(".list-banners").exists()).toBe(false);
  });

  it("asks the person to sign in again for a signed out account", async () => {
    const { wrapper } = await setup([status({ problem: "signed_out" })]);
    expect(wrapper.text()).toContain("GitHub doesn't accept ada's sign-in any more.");
    const link = wrapper.findAll("a").find((item) => item.text().includes("Sign in again"));
    expect(link?.attributes("href")).toBe("/settings/accounts");
  });

  it("names every signed out account in accounts store order", async () => {
    const ben: Account = {
      id: 2,
      login: "ben",
      label: "Work",
      avatar_url: null,
      scopes: [],
    };
    const { wrapper } = await setup(
      [
        status({ account_id: 2, problem: "signed_out" }),
        status({ account_id: 1, problem: "signed_out" }),
      ],
      [],
      [ACCOUNT, ben],
    );
    expect(wrapper.text()).toContain(
      "GitHub doesn't accept the sign-ins of ada and ben any more.",
    );
  });

  it("shows when the offline copy is from", async () => {
    const at = new Date(2026, 0, 1, 14, 5, 0).getTime() / 1000;
    const { wrapper } = await setup([
      status({ problem: "offline", last_synced_at: at }),
    ]);
    expect(wrapper.text()).toContain(
      `You're offline. This is how it was at ${formatClock(at)}.`,
    );
  });

  it("shows when a rate limit continues", async () => {
    const at = new Date(2026, 0, 1, 15, 30, 0).getTime() / 1000;
    const { wrapper } = await setup([
      status({
        problem: "rate_limited",
        budget: { limit: 5000, remaining: 10, resets_at: at },
      }),
    ]);
    expect(wrapper.text()).toContain(
      `GitHub is limiting requests. PRism will continue at ${formatClock(at)}.`,
    );
  });

  it.each([
    ["outage", "GitHub is having a problem."],
    ["keychain", syncProblemSentence("keychain")],
    ["unexpected", "Something went wrong while syncing."],
  ] as const)("shows plain words for %s", async (problem, expected) => {
    const { wrapper } = await setup([status({ problem })]);
    expect(wrapper.text()).toContain(expected);
    expect(wrapper.findAll("a")).toHaveLength(0);
  });

  it("shows only one banner, preferring the sync problem", async () => {
    const { wrapper } = await setup(
      [status({ problem: "offline" })],
      ["acme/web#12"],
    );
    expect(wrapper.text()).toContain("You're offline.");
    expect(wrapper.text()).not.toContain("GitHub won't let PRism read");
  });

  it("names unreadable pull requests and opens the access page", async () => {
    const { wrapper } = await setup([status()], ["acme/web#12", "acme/private#7"]);
    expect(wrapper.text()).toContain("GitHub won't let PRism read acme/web#12 and acme/private#7.");
    const button = wrapper.findAll("button").find((item) =>
      item.text().includes("Review access on GitHub"),
    );
    expect(button).toBeDefined();
    await button?.trigger("click");
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(backendMock.githubAccessUrl).toHaveBeenCalledOnce();
    expect(backendMock.openUrl).toHaveBeenCalledWith(
      "https://github.com/settings/applications",
    );
  });
});
