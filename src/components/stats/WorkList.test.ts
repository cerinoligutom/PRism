import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h, nextTick, watch } from "vue";
import { createMemoryHistory, createRouter } from "vue-router";

import type { PullRequestKey, WorkItem, WorkStats } from "@/api/types";
import { formatExactTime, formatRelativeAgo } from "@/lib/format";
import PRismLines from "@/components/ui/PRismLines.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { stateTip } from "@/lib/tips";
import { tooltipOf } from "@/testing/tooltips";
import WorkList from "./WorkList.vue";

const backendMock = vi.hoisted(() => ({
  findPullRequest:
    vi.fn<(owner: string, repo: string, number: number) => Promise<PullRequestKey | null>>(),
  openUrl: vi.fn<(url: string) => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const Empty = defineComponent({ render: () => h("div") });
const wrappers: Array<{ unmount: () => void }> = [];
const NOW = Math.floor(Date.now() / 1000);

function item(overrides: Partial<WorkItem> = {}): WorkItem {
  return {
    id: "PR_482",
    owner: "acme",
    repo: "web",
    number: 482,
    url: "https://github.com/acme/web/pull/482",
    title: "Cache GraphQL answers",
    author: { login: "ada", avatar_url: null, is_bot: false },
    state: "merged",
    is_draft: false,
    additions: 20,
    deletions: 10,
    at: NOW - 3600,
    seconds: 7200,
    verdict: "approved",
    ...overrides,
  };
}

function stats(overrides: Partial<Pick<WorkStats, "merged" | "reviewed">> = {}): WorkStats {
  return {
    now: {
      opened: 0,
      merged: 23,
      closed: 0,
      additions: 0,
      deletions: 0,
      merged_after_review: 0,
      merged_first_try: 0,
      merge_seconds: null,
      first_review_seconds: null,
      reviewed: 41,
      approved: 0,
      changes_requested: 0,
      commented: 0,
      code_comments: 0,
      answer_seconds: null,
    },
    before: {
      opened: 0,
      merged: 0,
      closed: 0,
      additions: 0,
      deletions: 0,
      merged_after_review: 0,
      merged_first_try: 0,
      merge_seconds: null,
      first_review_seconds: null,
      reviewed: 0,
      approved: 0,
      changes_requested: 0,
      commented: 0,
      code_comments: 0,
      answer_seconds: null,
    },
    parts: [],
    repositories: [],
    people: [],
    merged: [],
    reviewed: [],
    ...overrides,
  };
}

async function setup(
  overrides: Partial<Pick<WorkStats, "merged" | "reviewed">> = {},
  range: "week" | "month" = "month",
) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: "/stats", component: Empty }],
  });
  await router.push("/stats");
  await router.isReady();
  const wrapper = mount(WorkList, {
    props: { stats: stats(overrides), range },
    global: { plugins: [pinia, router] },
    attachTo: document.body,
  });
  wrappers.push(wrapper);
  return { wrapper, router };
}

/** Puts the list on a page 600 high, where 500 more are above the row while a pull request is open. */
function narrowsWhenOpen(
  wrapper: Awaited<ReturnType<typeof setup>>["wrapper"],
  router: Awaited<ReturnType<typeof setup>>["router"],
  above: number,
) {
  const row = wrapper.get<HTMLElement>(".work-list__row").element;
  const page = document.createElement("div");
  page.className = "scroll";
  document.body.append(page);
  page.append(wrapper.element);
  let more = 0;
  watch(
    () => router.currentRoute.value.query.pr,
    (pr) => {
      more = pr === undefined ? 0 : 500;
    },
  );
  const top = () => above + more - page.scrollTop;
  vi.spyOn(page, "getBoundingClientRect").mockReturnValue({ top: 0, bottom: 600 } as DOMRect);
  vi.spyOn(row, "getClientRects").mockReturnValue([{}] as unknown as DOMRectList);
  vi.spyOn(row, "getBoundingClientRect").mockImplementation(
    () => ({ top: top(), bottom: top() + 36 }) as DOMRect,
  );
  return { page, row, top };
}

describe("WorkList", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.findPullRequest.mockResolvedValue({ account_id: 1, id: "PR_482" });
    backendMock.openUrl.mockResolvedValue(undefined);
  });

  afterEach(() => {
    while (wrappers.length > 0) wrappers.pop()?.unmount();
    document.body.innerHTML = "";
  });

  it("shows Merged and Reviewed counts, heads and rows", async () => {
    const merged = [
      item({ title: "First try", number: 1, url: "https://github.com/acme/web/pull/1" }),
      item({
        title: "After changes",
        number: 2,
        url: "https://github.com/acme/web/pull/2",
        verdict: "changes_requested",
      }),
      item({
        title: "Not reviewed",
        number: 3,
        url: "https://github.com/acme/web/pull/3",
        verdict: null,
        seconds: null,
      }),
      item({
        title: "Draft one",
        number: 4,
        url: "https://github.com/acme/web/pull/4",
        state: "open",
        is_draft: true,
      }),
    ];
    const reviewed = [
      item({
        title: "Other one",
        number: 9,
        url: "https://github.com/acme/web/pull/9",
        state: "open",
        is_draft: false,
        author: { login: "ben-okafor", avatar_url: null, is_bot: false },
        verdict: "approved",
      }),
      item({
        title: "Another",
        number: 10,
        url: "https://github.com/acme/web/pull/10",
        verdict: "changes_requested",
      }),
      item({
        title: "Third",
        number: 11,
        url: "https://github.com/acme/web/pull/11",
        verdict: "commented",
      }),
    ];
    const { wrapper } = await setup({ merged, reviewed });
    const radios = wrapper.findAll('[role="radio"]');
    expect(radios.map((radio) => radio.text())).toEqual(["Merged 23", "Reviewed 41"]);
    expect(wrapper.get(".work-list__heads").text()).toContain("Review");
    expect(wrapper.get(".work-list__heads").text()).toContain("Time to merge");
    expect(wrapper.get(".work-list__heads").text()).toContain("Merged");
    const rows = wrapper.findAll(".work-list__row");
    expect(rows).toHaveLength(4);
    expect(rows[0]?.attributes("href")).toBe("https://github.com/acme/web/pull/1");
    expect(rows[0]?.text()).toContain("First try");
    expect(rows[0]?.get(".work-list__ref").text()).toContain("acme/web #1");
    expect(rows[0]?.get(".state").attributes("aria-label")).toBe("Merged");
    expect(rows[1]?.text()).toContain("After changes");
    expect(rows[2]?.text()).toContain("Not reviewed");
    expect(rows[3]?.get(".state").attributes("aria-label")).toBe("Draft");
    expect(tooltipOf(wrapper, ".work-list__row .state")).toMatchObject({
      ...stateTip("merged"),
      side: "left",
    });
    expect(tooltipOf(wrapper, ".work-list__row .lines")).toMatchObject({
      text: "20 lines added, 10 removed",
      disabled: false,
    });
    expect(rows[0]?.getComponent(PRismLines).props()).toMatchObject({ added: 20, removed: 10 });
    expect(rows[0]?.get(".work-list__duration").text()).toBe("2h");
    expect(rows[2]?.get(".work-list__duration").text()).toBe("");
    expect(rows[0]?.get(".work-list__when").text()).toBe(formatRelativeAgo(NOW - 3600, NOW));
    const rowTooltips = wrapper
      .findAllComponents(PRismTooltip)
      .map((tip) => tip.props("text"));
    expect(rowTooltips).toContain(formatExactTime(NOW - 3600));
    expect(rowTooltips).toContain("Reviewed, and nobody requested changes");
    expect(rowTooltips).toContain("Someone requested changes before it was merged");
    expect(rowTooltips).toContain("Merged without a review by someone else");

    await radios[1]?.trigger("click");
    await nextTick();
    expect(wrapper.get(".work-list__heads").text()).toContain("Your verdict");
    expect(wrapper.get(".work-list__heads").text()).toContain("You took");
    expect(wrapper.get(".work-list__heads").text()).toContain("Reviewed");
    const reviewedRows = wrapper.findAll(".work-list__row");
    expect(reviewedRows).toHaveLength(3);
    expect(reviewedRows[0]?.text()).toContain("ben-okafor");
    expect(reviewedRows[0]?.get(".state").attributes("aria-label")).toBe("Open");
    expect(reviewedRows[0]?.text()).toContain("Approved");
    expect(reviewedRows[1]?.text()).toContain("Changes requested");
    expect(reviewedRows[2]?.text()).toContain("Commented");
    const reviewedTooltips = wrapper
      .findAllComponents(PRismTooltip)
      .map((tip) => tip.props("text"));
    expect(reviewedTooltips).toContain("You approved it");
    expect(reviewedTooltips).toContain("You requested changes");
    expect(reviewedTooltips).toContain(
      "You commented without approving or requesting changes",
    );
  });

  it("shows 20 rows and 20 more, starting again on a new kind or range", async () => {
    const merged = Array.from({ length: 45 }, (_, index) =>
      item({ number: index + 1, url: `https://github.com/acme/web/pull/${index + 1}` }),
    );
    const reviewed = Array.from({ length: 25 }, (_, index) =>
      item({
        number: 100 + index,
        url: `https://github.com/acme/web/pull/${100 + index}`,
      }),
    );
    const { wrapper } = await setup({ merged, reviewed });
    expect(wrapper.findAll(".work-list__row")).toHaveLength(20);
    const more = wrapper.get(".work-list__footer button");
    expect(more.text()).toBe("Show 20 more");
    await more.trigger("click");
    expect(wrapper.findAll(".work-list__row")).toHaveLength(40);
    expect(wrapper.get(".work-list__footer button").text()).toBe("Show 5 more");
    await wrapper.get(".work-list__footer button").trigger("click");
    expect(wrapper.findAll(".work-list__row")).toHaveLength(45);
    expect(wrapper.find(".work-list__footer").exists()).toBe(false);

    await wrapper.findAll('[role="radio"]')[1]?.trigger("click");
    await nextTick();
    expect(wrapper.findAll(".work-list__row")).toHaveLength(20);
    expect(wrapper.get(".work-list__footer button").text()).toBe("Show 5 more");
    await wrapper.get(".work-list__footer button").trigger("click");
    expect(wrapper.findAll(".work-list__row")).toHaveLength(25);
    await wrapper.findAll('[role="radio"]')[0]?.trigger("click");
    await nextTick();
    await wrapper.get(".work-list__footer button").trigger("click");
    expect(wrapper.findAll(".work-list__row")).toHaveLength(40);
    await wrapper.setProps({ range: "week" });
    await nextTick();
    expect(wrapper.findAll(".work-list__row")).toHaveLength(20);
  });

  it("opens a known pull request in PRism with a plain click", async () => {
    const { wrapper, router } = await setup({
      merged: [item({ number: 482 })],
    });
    const anchor = wrapper.get(".work-list__row");
    const click = new MouseEvent("click", { bubbles: true, cancelable: true });
    anchor.element.dispatchEvent(click);
    expect(click.defaultPrevented).toBe(true);
    await flushPromises();
    expect(backendMock.findPullRequest).toHaveBeenCalledWith("acme", "web", 482);
    expect(router.currentRoute.value.query.pr).toBe("1:PR_482");
    expect(backendMock.openUrl).not.toHaveBeenCalled();
  });

  it("opens a pull request PRism doesn't know in the browser", async () => {
    backendMock.findPullRequest.mockResolvedValue(null);
    const { wrapper, router } = await setup({
      merged: [item({ number: 482 })],
    });
    const anchor = wrapper.get(".work-list__row");
    const click = new MouseEvent("click", { bubbles: true, cancelable: true });
    anchor.element.dispatchEvent(click);
    expect(click.defaultPrevented).toBe(true);
    await flushPromises();
    expect(backendMock.openUrl).toHaveBeenCalledWith("https://github.com/acme/web/pull/482");
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("opens in the browser with Cmd, Ctrl or the middle button", async () => {
    const { wrapper, router } = await setup({
      merged: [item({ number: 482 })],
    });
    const anchor = wrapper.get(".work-list__row");
    for (const init of [{ metaKey: true }, { ctrlKey: true }]) {
      const click = new MouseEvent("click", { bubbles: true, cancelable: true, ...init });
      anchor.element.dispatchEvent(click);
      expect(click.defaultPrevented).toBe(true);
      await flushPromises();
    }
    const middle = new MouseEvent("auxclick", { bubbles: true, cancelable: true, button: 1 });
    anchor.element.dispatchEvent(middle);
    expect(middle.defaultPrevented).toBe(true);
    await flushPromises();
    expect(backendMock.findPullRequest).not.toHaveBeenCalled();
    expect(backendMock.openUrl).toHaveBeenCalledTimes(3);
    expect(backendMock.openUrl).toHaveBeenLastCalledWith("https://github.com/acme/web/pull/482");
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("gives the focus back to the row that opened the pull request", async () => {
    const { wrapper, router } = await setup({
      merged: [item({ number: 482 })],
    });
    const anchor = wrapper.get(".work-list__row");
    anchor.element.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true }));
    await flushPromises();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_482");
    expect(document.activeElement).not.toBe(anchor.element);
    await router.replace({ path: "/stats", query: {} });
    await flushPromises();
    await nextTick();
    expect(document.activeElement).toBe(anchor.element);
  });

  it("marks the opened row, however it was opened", async () => {
    const other = item({ id: "PR_7", number: 7, url: "https://github.com/acme/web/pull/7" });
    const { wrapper, router } = await setup({ merged: [item(), other] });
    expect(wrapper.find(".work-list__row--open").exists()).toBe(false);

    await router.push({ path: "/stats", query: { pr: "1:PR_7" } });
    await nextTick();

    const open = wrapper.findAll(".work-list__row--open");
    expect(open).toHaveLength(1);
    expect(open[0]?.attributes("href")).toBe("https://github.com/acme/web/pull/7");
    expect(open[0]?.attributes("aria-current")).toBe("true");
  });

  it("doesn't move the page for a row that isn't in view", async () => {
    const { wrapper, router } = await setup({ merged: [item()] });
    const { page, top } = narrowsWhenOpen(wrapper, router, 5_000);

    await router.push({ path: "/stats", query: { pr: "1:PR_482" } });
    await flushPromises();

    expect(page.scrollTop).toBe(0);
    expect(top()).toBe(5_500);
  });

  it("keeps the row in its place when the page gets narrower or wider", async () => {
    const { wrapper, router } = await setup({ merged: [item()] });
    const { page, row, top } = narrowsWhenOpen(wrapper, router, 400);
    page.scrollTop = 100;

    row.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true }));
    await flushPromises();
    expect(page.scrollTop).toBe(600);
    expect(top()).toBe(300);

    await router.replace({ path: "/stats", query: {} });
    await flushPromises();
    expect(page.scrollTop).toBe(100);
    expect(top()).toBe(300);
  });
});
