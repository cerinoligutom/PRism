import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { SyncStatus as SyncStatusData } from "@/api/types";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";

const backendMock = vi.hoisted(() => ({
  syncNow: vi.fn<() => Promise<void>>(),
  getSyncStatus: vi.fn<() => Promise<SyncStatusData[]>>(),
  on: vi.fn<() => () => void>(),
}));

const push = vi.hoisted(() => vi.fn<(path: string) => Promise<void>>());

vi.mock("@/api", () => ({ backend: backendMock }));
vi.mock("vue-router", () => ({ useRouter: () => ({ push }) }));

import { useSyncStore } from "@/stores/sync";
import SyncStatus from "./SyncStatus.vue";

const NOW = Math.floor(Date.now() / 1000);

function status(overrides: Partial<SyncStatusData> = {}): SyncStatusData {
  return {
    account_id: 1,
    phase: "waiting",
    last_synced_at: NOW - 20,
    next_sync_at: NOW + 40,
    progress: null,
    problem: null,
    unreadable: [],
    budget: null,
    ...overrides,
  };
}

function setup(statuses: SyncStatusData[]) {
  const pinia = createPinia();
  setActivePinia(pinia);
  useSyncStore().statuses = statuses;
  return mount(SyncStatus, { global: { plugins: [pinia] } });
}

describe("SyncStatus", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.syncNow.mockResolvedValue(undefined);
  });

  it("shows how long ago it synced", () => {
    const wrapper = setup([status({ last_synced_at: NOW - 20 })]);
    expect(wrapper.text()).toMatch(/^Synced 20s ago$/);
  });

  it("shows minutes and hours with the short time format", () => {
    expect(setup([status({ last_synced_at: NOW - 38 * 60 })]).text()).toBe(
      "Synced 38m ago",
    );
    expect(setup([status({ last_synced_at: NOW - 3 * 3600 })]).text()).toBe(
      "Synced 3h ago",
    );
  });

  it("shows first sync progress", () => {
    const wrapper = setup([status({ progress: { done: 12, total: 30 } })]);
    expect(wrapper.text()).toBe("Loading 12 of 30");
  });

  it("shows a problem in a few words", () => {
    expect(setup([status({ problem: "signed_out" })]).text()).toBe("Signed out");
    expect(setup([status({ problem: "offline" })]).text()).toBe("Offline");
    expect(setup([status({ problem: "outage" })]).text()).toBe("GitHub has a problem");
    expect(setup([status({ problem: "rate_limited" })]).text()).toBe("Limited by GitHub");
  });

  it("turns its icon while it syncs, also while a problem is shown", () => {
    const busy = (overrides: Partial<SyncStatusData>): boolean =>
      setup([status(overrides)]).find(".sync__icon").classes().includes("icon--spin");
    expect(busy({ phase: "syncing" })).toBe(true);
    expect(busy({ phase: "syncing", problem: "offline" })).toBe(true);
    expect(busy({ problem: "offline" })).toBe(false);
    expect(busy({})).toBe(false);
  });

  it("says when there is no account", () => {
    expect(setup([]).text()).toBe("Not signed in");
  });

  it("uses the sync problem's icon, tone and tooltip", () => {
    const offline = setup([status({ problem: "offline" })]);
    expect(offline.get(".sync__icon").classes()).toContain("sync__icon--warning");
    expect(offline.get(".sync__icon").classes()).not.toContain("icon--sm");
    expect(offline.get(".sync").classes()).toContain("sync--problem");
    expect(offline.findComponent(PRismTooltip).props("text")).toBe("Sync now");

    const signedOut = setup([status({ problem: "signed_out" })]);
    expect(signedOut.get(".sync__icon").classes()).toContain("sync__icon--danger");
    expect(signedOut.findComponent(PRismTooltip).props("text")).toBe("Sign in again");
    expect(signedOut.get(".sync").classes()).toContain("sync--problem");
  });

  it("keeps the plain refresh icon and no problem tone when syncing works", () => {
    const wrapper = setup([status()]);
    expect(wrapper.get(".sync__icon").classes()).toContain("icon");
    expect(wrapper.get(".sync__icon").classes()).not.toContain("icon--sm");
    expect(wrapper.get(".sync__icon").classes()).not.toContain("sync__icon--warning");
    expect(wrapper.get(".sync__icon").classes()).not.toContain("sync__icon--danger");
    expect(wrapper.get(".sync").classes()).not.toContain("sync--problem");
    expect(wrapper.findComponent(PRismTooltip).props("text")).toBe("Sync now");
  });

  it("syncs when clicked", async () => {
    const wrapper = setup([status()]);
    await wrapper.get("button").trigger("click");
    expect(backendMock.syncNow).toHaveBeenCalledOnce();
    expect(push).not.toHaveBeenCalled();
  });

  it("leads to the accounts when one is signed out, because a sync can't help", async () => {
    const wrapper = setup([status({ problem: "signed_out" })]);
    await wrapper.get("button").trigger("click");
    expect(push).toHaveBeenCalledWith("/settings/accounts");
    expect(backendMock.syncNow).not.toHaveBeenCalled();
  });
});
