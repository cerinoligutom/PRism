import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h } from "vue";
import { createMemoryHistory, createRouter } from "vue-router";

import type { Account, ActivityItem, PullRequestKey } from "@/api/types";
import { makeTestAsk } from "@/lib/testFixtures";
import { useAccountsStore } from "@/stores/accounts";
import { useActivityStore } from "@/stores/activity";
import ActivityView from "./ActivityView.vue";

const backendMock = vi.hoisted(() => ({
  getActivity: vi.fn<() => Promise<ActivityItem[]>>(),
  markSeen: vi.fn<(key: PullRequestKey, asks: readonly string[]) => Promise<void>>(),
  markAllSeen: vi.fn<() => Promise<void>>(),
  on: vi.fn(() => () => undefined),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const Empty = defineComponent({ render: () => h("div") });

const ACCOUNTS: Account[] = [
  { id: 1, login: "ada", label: "Personal", avatar_url: null, scopes: [] },
  { id: 2, login: "ben", label: "Work", avatar_url: null, scopes: [] },
];

function item(
  at: number,
  state: ActivityItem["state"],
  key: string,
  kind: ActivityItem["ask"]["kind"] = "mention",
): ActivityItem {
  return {
    pull_request: { account_id: 1, id: `PR_${key}` },
    owner: "acme",
    repo: "web",
    number: 482,
    title: "Cache GraphQL answers",
    ask: makeTestAsk({
      key,
      kind,
      at,
      excerpt: "Can you check this?",
    }),
    noticed_at: at,
    state,
  };
}

async function setup(items: ActivityItem[]) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const accounts = useAccountsStore();
  accounts.accounts = ACCOUNTS;
  accounts.loaded = true;
  backendMock.getActivity.mockResolvedValue(items);
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/activity", component: Empty },
      { path: "/", component: Empty },
    ],
  });
  await router.push("/activity");
  await router.isReady();
  const wrapper = mount(ActivityView, {
    global: { plugins: [pinia, router] },
    attachTo: document.body,
  });
  await flushPromises();
  return { wrapper, router, activity: useActivityStore() };
}

describe("ActivityView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    backendMock.markSeen.mockResolvedValue(undefined);
    backendMock.markAllSeen.mockResolvedValue(undefined);
  });

  afterEach(() => {
    document.body.innerHTML = "";
  });

  it("groups by day, shows what is over and opens a line at its ask", async () => {
    const now = Math.floor(Date.now() / 1000);
    const items = [
      item(now - 60, "new", "a", "reply"),
      item(now - 86_400, "over", "b", "mention"),
    ];
    const { wrapper, router } = await setup(items);
    expect(wrapper.text()).toContain("Today");
    expect(wrapper.text()).toContain("Yesterday");
    expect(wrapper.text()).toContain("No longer needs you");
    const rows = wrapper.findAll(".item");
    expect(rows).toHaveLength(2);
    await rows[0]?.trigger("click");
    await flushPromises();
    expect(backendMock.markSeen).toHaveBeenCalledWith({ account_id: 1, id: "PR_a" }, ["a"]);
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
    expect(router.currentRoute.value.query.ask).toBe("a");
  });

  it("filters out what is over and remembers the choice", async () => {
    const now = Math.floor(Date.now() / 1000);
    const items = [
      item(now - 60, "new", "a", "reply"),
      item(now - 120, "over", "b", "mention"),
    ];
    const { wrapper } = await setup(items);
    const still = wrapper.findAll('[role="radio"]').find((radio) =>
      radio.text().includes("Still needs you"),
    );
    await still?.trigger("click");
    await flushPromises();
    expect(wrapper.findAll(".item")).toHaveLength(1);
    expect(window.localStorage.getItem("prism:activity:filter")).toBe("needs_you");
  });

  it("marks all as seen only when something is new", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper } = await setup([
      item(now - 60, "new", "a", "reply"),
      item(now - 120, "seen", "b", "mention"),
    ]);
    const markAll = wrapper.findAll("button").find((button) =>
      button.text().includes("Mark all as seen"),
    );
    expect(markAll).toBeDefined();
    await markAll?.trigger("click");
    await flushPromises();
    expect(backendMock.markAllSeen).toHaveBeenCalledOnce();
    expect(
      wrapper.findAll("button").some((button) => button.text().includes("Mark all as seen")),
    ).toBe(false);
  });

  it("opens the focused line with Enter", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper, router } = await setup([
      item(now - 60, "seen", "a", "reply"),
    ]);
    const row = wrapper.get(".item");
    if (row.element instanceof HTMLElement) row.element.focus();
    await row.trigger("keydown", { key: "Enter" });
    await flushPromises();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
    expect(router.currentRoute.value.query.ask).toBe("a");
  });

  it("moves focus between lines with the arrow keys and j and k", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper } = await setup([
      item(now - 60, "new", "a", "reply"),
      item(now - 120, "seen", "b", "mention"),
      item(now - 180, "seen", "c", "review_requested"),
    ]);
    const rows = wrapper.findAll(".item");
    const first = rows[0]?.element;
    if (!(first instanceof HTMLButtonElement)) throw new Error("missing row");
    first.focus();
    await wrapper.get(".list__scroll").trigger("keydown", { key: "j" });
    expect(document.activeElement).toBe(rows[1]?.element);
    await wrapper.get(".list__scroll").trigger("keydown", { key: "ArrowDown" });
    expect(document.activeElement).toBe(rows[2]?.element);
    await wrapper.get(".list__scroll").trigger("keydown", { key: "k" });
    expect(document.activeElement).toBe(rows[1]?.element);
  });

  it("shows the empty sentence when something was over", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper, activity } = await setup([item(now - 60, "over", "a", "mention")]);
    activity.setFilter("needs_you");
    await flushPromises();
    expect(wrapper.text()).toContain("Nothing needs you now.");
  });
});
