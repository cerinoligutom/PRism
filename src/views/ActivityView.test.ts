import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h, nextTick } from "vue";
import { createMemoryHistory, createRouter } from "vue-router";

import type { Account, ActivityItem, PullRequestKey } from "@/api/types";
import { useKeyboardShortcuts } from "@/composables/useKeyboardShortcuts";
import { makeTestAsk } from "@/lib/testFixtures";
import { useAccountsStore } from "@/stores/accounts";
import { useActivityStore } from "@/stores/activity";
import ActivityView from "./ActivityView.vue";

const wrappers: Array<{ unmount: () => void }> = [];

const backendMock = vi.hoisted(() => ({
  getActivity: vi.fn<() => Promise<ActivityItem[]>>(),
  markSeen: vi.fn<(key: PullRequestKey, asks: readonly string[]) => Promise<void>>(),
  markAllSeen: vi.fn<() => Promise<void>>(),
  openUrl: vi.fn<(url: string) => Promise<void>>(),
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
  prId = `PR_${key}`,
): ActivityItem {
  return {
    pull_request: { account_id: 1, id: prId },
    owner: "acme",
    repo: "web",
    number: 482,
    title: "Cache GraphQL answers",
    base_branch: "main",
    ask: makeTestAsk({
      key,
      kind,
      at,
      excerpt: "Can you check this?",
    }),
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
  const Host = defineComponent({
    setup() {
      useKeyboardShortcuts({ openShortcuts: () => undefined });
      return () => h(ActivityView);
    },
  });
  const wrapper = mount(Host, {
    global: { plugins: [pinia, router] },
    attachTo: document.body,
  });
  wrappers.push(wrapper);
  await flushPromises();
  return { wrapper, router, activity: useActivityStore() };
}

describe("ActivityView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    backendMock.markSeen.mockResolvedValue(undefined);
    backendMock.markAllSeen.mockResolvedValue(undefined);
    backendMock.openUrl.mockResolvedValue(undefined);
  });

  afterEach(() => {
    while (wrappers.length > 0) wrappers.pop()?.unmount();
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
    expect(rows[0]?.attributes("data-row-key")).toBe("1:PR_a");
    expect(rows[0]?.attributes("data-row-url")).toBe("https://github.com/acme/web/pull/1#ask");
    expect(rows[0]?.attributes("data-row-ask")).toBe("a");
    expect(rows[0]?.attributes("data-row-title")).toBeDefined();
    await rows[0]?.trigger("click");
    await flushPromises();
    expect(backendMock.markSeen).not.toHaveBeenCalled();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_a");
    expect(router.currentRoute.value.query.ask).toBe("a");
    await nextTick();
    expect(wrapper.get(`[data-row-key="1:PR_a"]`).classes()).toContain("item--open");
  });

  it("names a pull request once under the last entry of its run", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper } = await setup([
      item(now - 60, "over", "a", "reply", "PR_482"),
      item(now - 120, "seen", "b", "mention", "PR_482"),
    ]);
    const rows = wrapper.findAll(".item");
    expect(rows).toHaveLength(2);
    expect(rows[0]?.find(".item__pr").exists()).toBe(false);
    expect(rows[0]?.classes()).toContain("item--in-run");
    expect(rows[0]?.classes()).not.toContain("item--run-last");
    expect(rows[0]?.find(".item__line .item__over").exists()).toBe(true);
    expect(rows[1]?.find(".item__pr").exists()).toBe(true);
    expect(rows[1]?.classes()).toContain("item--run-last");
    const html = rows[0]?.html() ?? "";
    expect(html.indexOf("No longer needs you")).toBeLessThan(html.indexOf("<time"));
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

  it("starts at the top after choosing another filter", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper, activity } = await setup([item(now - 60, "seen", "a", "reply")]);
    wrapper.get(".list__scroll").element.scrollTop = 400;
    activity.setFilter("needs_you");
    await flushPromises();
    expect(wrapper.get(".list__scroll").element.scrollTop).toBe(0);
  });

  it("puts Mark all as seen in front of the filter", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper } = await setup([
      item(now - 60, "new", "a", "reply"),
    ]);
    const markAll = wrapper
      .findAll("button")
      .find((button) => button.text().includes("Mark all as seen"));
    const filter = wrapper.get('[aria-label="Activity filter"]');
    if (markAll === undefined) throw new Error("missing Mark all as seen");
    expect(
      markAll.element.compareDocumentPosition(filter.element) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).not.toBe(0);
  });

  it("marks all as seen only when something is new and focuses the active filter", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper } = await setup([
      item(now - 60, "new", "a", "reply"),
      item(now - 120, "seen", "b", "mention"),
    ]);
    const markAll = wrapper.findAll("button").find((button) =>
      button.text().includes("Mark all as seen"),
    );
    expect(markAll).toBeDefined();
    (markAll?.element as HTMLElement | undefined)?.focus();
    await markAll?.trigger("click");
    await flushPromises();
    await nextTick();
    expect(backendMock.markAllSeen).toHaveBeenCalledOnce();
    expect(
      wrapper.findAll("button").some((button) => button.text().includes("Mark all as seen")),
    ).toBe(false);
    const active = wrapper.get('[role="radio"][aria-checked="true"]');
    expect(document.activeElement).toBe(active.element);
  });

  it("opens the focused line with Enter", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper, router } = await setup([
      item(now - 60, "seen", "a", "reply"),
    ]);
    const row = wrapper.get(".item");
    if (row.element instanceof HTMLElement) row.element.focus();
    window.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true }),
    );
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
    const press = (key: string) => {
      window.dispatchEvent(
        new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }),
      );
    };
    press("j");
    expect(document.activeElement).toBe(rows[1]?.element);
    press("ArrowDown");
    expect(document.activeElement).toBe(rows[2]?.element);
    press("k");
    expect(document.activeElement).toBe(rows[1]?.element);
  });

  it("opens the line's GitHub and Unravel addresses from a focused row", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper } = await setup([item(now - 60, "seen", "a", "reply")]);
    const row = wrapper.get('[data-row-key="1:PR_a"]');
    if (row.element instanceof HTMLElement) row.element.focus();
    window.dispatchEvent(
      new KeyboardEvent("keydown", { key: "o", bubbles: true, cancelable: true }),
    );
    expect(backendMock.openUrl).toHaveBeenLastCalledWith(
      "https://github.com/acme/web/pull/1#ask",
    );
    window.dispatchEvent(
      new KeyboardEvent("keydown", { key: "u", bubbles: true, cancelable: true }),
    );
    expect(backendMock.openUrl).toHaveBeenLastCalledWith(
      "https://www.unravel.sh/acme/web/pull/1",
    );
  });

  it("moves the open pane to the next line's ask with j", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper, router } = await setup([
      item(now - 60, "seen", "a", "reply"),
      item(now - 120, "seen", "b", "mention"),
    ]);
    await wrapper.get('[data-row-key="1:PR_a"]').trigger("click");
    await flushPromises();
    expect(router.currentRoute.value.query.ask).toBe("a");
    window.dispatchEvent(
      new KeyboardEvent("keydown", { key: "j", bubbles: true, cancelable: true }),
    );
    await flushPromises();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_b");
    expect(router.currentRoute.value.query.ask).toBe("b");
  });

  it("shows the empty title when something was over", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper, activity } = await setup([item(now - 60, "over", "a", "mention")]);
    activity.setFilter("needs_you");
    await flushPromises();
    expect(wrapper.text()).toContain("Nothing needs you now");
  });

  it("makes each day a heading", async () => {
    const now = Math.floor(Date.now() / 1000);
    const { wrapper } = await setup([
      item(now - 60, "new", "a", "reply"),
      item(now - 86_400, "seen", "b", "mention"),
    ]);
    expect(wrapper.findAll(".activity-day h2").map((heading) => heading.text())).toEqual([
      "Today",
      "Yesterday",
    ]);
  });
});
