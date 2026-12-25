import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h, nextTick } from "vue";
import { createMemoryHistory, createRouter } from "vue-router";

import type {
  Account,
  HistoryStatus,
  PullRequestKey,
  SyncStatus,
  WorkItem,
  WorkNumbers,
  WorkSpan,
  WorkStats,
} from "@/api/types";
import PRismEmpty from "@/components/ui/PRismEmpty.vue";
import PRismStat from "@/components/ui/PRismStat.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { spanSummary, workSpan, type WorkRange } from "@/lib/workSpan";
import { useAccountsStore } from "@/stores/accounts";
import { useSyncStore } from "@/stores/sync";
import { useWorkStore } from "@/stores/work";
import StatsView from "./StatsView.vue";

const backendMock = vi.hoisted(() => ({
  getWorkStats:
    vi.fn<(accountId: number | null, span: WorkSpan) => Promise<WorkStats>>(),
  loadHistory: vi.fn<(since: number) => Promise<void>>(),
  getHistoryStatus: vi.fn<() => Promise<HistoryStatus[]>>(),
  findPullRequest:
    vi.fn<(owner: string, repo: string, number: number) => Promise<PullRequestKey | null>>(),
  openUrl: vi.fn<(url: string) => Promise<void>>(),
  getPullRequest: vi.fn<() => Promise<never>>(),
  on: vi.fn<(name: string, handler: (payload: unknown) => void) => () => void>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const Empty = defineComponent({ render: () => h("div") });
const wrappers: Array<{ unmount: () => void }> = [];
const handlers = new Map<string, (payload: unknown) => void>();
const NOW = Math.floor(Date.now() / 1000);

const ACCOUNT: Account = {
  id: 1,
  login: "ada",
  label: "Personal",
  avatar_url: null,
  scopes: [],
};

function numbers(overrides: Partial<WorkNumbers> = {}): WorkNumbers {
  return {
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
    ...overrides,
  };
}

function history(overrides: Partial<HistoryStatus> = {}): HistoryStatus {
  return {
    account_id: 1,
    known_since: 0,
    refreshed_at: NOW,
    progress: null,
    problem: null,
    ...overrides,
  };
}

function syncStatus(overrides: Partial<SyncStatus> = {}): SyncStatus {
  return {
    account_id: 1,
    phase: "waiting",
    last_synced_at: NOW - 60,
    next_sync_at: NOW + 60,
    progress: null,
    problem: null,
    unreadable: [],
    budget: null,
    ...overrides,
  };
}

function workItem(overrides: Partial<WorkItem> = {}): WorkItem {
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

function statsFor(
  span: WorkSpan,
  options: { merged?: readonly WorkItem[]; empty?: boolean } = {},
): WorkStats {
  if (options.empty === true) {
    return {
      now: numbers(),
      before: numbers(),
      parts: span.edges.slice(0, -1).map((from) => ({ from, merged: 0, reviewed: 0 })),
      repositories: [],
      people: [],
      merged: [],
      reviewed: [],
    };
  }
  const parts = span.edges.slice(0, -1).map((from) => ({ from, merged: 0, reviewed: 0 }));
  const last = parts[parts.length - 1];
  if (last !== undefined) {
    last.merged = 20;
    last.reviewed = 48;
  }
  return {
    now: numbers({
      opened: 26,
      merged: 20,
      closed: 2,
      additions: 8412,
      deletions: 3105,
      merged_after_review: 16,
      merged_first_try: 11,
      merge_seconds: 100_800,
      first_review_seconds: 10_800,
      reviewed: 48,
      approved: 28,
      changes_requested: 6,
      commented: 14,
      code_comments: 63,
      answer_seconds: 7200,
    }),
    before: numbers({
      opened: 26,
      merged: 18,
      closed: 2,
      merged_after_review: 16,
      merged_first_try: 11,
      merge_seconds: 122_400,
      first_review_seconds: 9000,
      reviewed: 44,
      approved: 28,
      changes_requested: 6,
      commented: 10,
      code_comments: 60,
      answer_seconds: 7200,
    }),
    parts,
    repositories: [
      { owner: "acme", name: "web", merged: 11, reviewed: 14, merge_seconds: 93_600 },
    ],
    people: [
      {
        person: { login: "ada", avatar_url: null, is_bot: false },
        reviewed_yours: 9,
        you_reviewed: 12,
      },
    ],
    merged: [...(options.merged ?? [workItem()])],
    reviewed: [
      workItem({
        number: 900,
        url: "https://github.com/acme/web/pull/900",
        title: "Review me",
        state: "open",
        author: { login: "ben-okafor", avatar_url: null, is_bot: false },
        verdict: "commented",
      }),
    ],
  };
}

async function settle(): Promise<void> {
  await nextTick();
  await flushPromises();
  await nextTick();
  await flushPromises();
}

async function setup(
  options: {
    statuses?: HistoryStatus[];
    syncStatuses?: SyncStatus[];
    stats?: (span: WorkSpan) => WorkStats | Promise<WorkStats>;
  } = {},
) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const accounts = useAccountsStore();
  accounts.accounts = [ACCOUNT];
  accounts.loaded = true;
  accounts.selectedId = null;
  const sync = useSyncStore();
  sync.statuses = options.syncStatuses ?? [];
  backendMock.getHistoryStatus.mockResolvedValue(options.statuses ?? [history()]);
  backendMock.loadHistory.mockResolvedValue(undefined);
  backendMock.getPullRequest.mockReturnValue(new Promise<never>(() => undefined));
  backendMock.getWorkStats.mockImplementation((_accountId, span) =>
    Promise.resolve(options.stats === undefined ? statsFor(span) : options.stats(span)),
  );
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/stats", component: Empty },
      { path: "/", component: Empty },
      { path: "/settings/accounts", component: Empty },
    ],
  });
  await router.push("/stats");
  await router.isReady();
  const wrapper = mount(StatsView, {
    global: { plugins: [pinia, router] },
    attachTo: document.body,
  });
  wrappers.push(wrapper);
  await settle();
  return { wrapper, router, work: useWorkStore() };
}

describe("StatsView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    handlers.clear();
    window.localStorage.clear();
    backendMock.on.mockImplementation((name, handler) => {
      handlers.set(name, handler);
      return () => {
        handlers.delete(name);
      };
    });
    backendMock.findPullRequest.mockResolvedValue(null);
    backendMock.openUrl.mockResolvedValue(undefined);
  });

  afterEach(() => {
    while (wrappers.length > 0) wrappers.pop()?.unmount();
    document.body.innerHTML = "";
  });

  it("shows the title, summary, range buttons and six large tiles", async () => {
    const { wrapper } = await setup();
    expect(wrapper.get("h1").text()).toBe("Stats");
    expect(wrapper.get(".page-head__summary").text()).toContain("to today");
    expect(wrapper.get('[aria-label="Time"]').findAll('[role="radio"]')).toHaveLength(4);
    const tiles = wrapper.findAllComponents(PRismStat);
    expect(tiles).toHaveLength(6);
    expect(tiles.every((tile) => tile.props("size") === "lg")).toBe(true);
    expect(tiles.map((tile) => tile.props("label"))).toEqual([
      "Merged",
      "Reviewed",
      "Approved first try",
      "Time to merge",
      "First review after",
      "You review after",
    ]);
    expect(wrapper.findAll(".stat[tabindex='0']")).toHaveLength(6);
    const tooltips = wrapper.findAllComponents(PRismTooltip);
    expect(tooltips.some((tip) => tip.props("text") === "Your pull requests that were merged.")).toBe(
      true,
    );
    expect(wrapper.get(".stats__body").text()).toContain("from 18");
    expect(wrapper.get(".stats__body").text()).toContain("up 2 from 18");
    expect(wrapper.get(".stats__body").text()).toContain("20 in 30 days");
    expect(wrapper.get(".stats__body").text()).toContain("48 in 30 days");
  });

  it("asks again for all four ranges", async () => {
    const { wrapper } = await setup();
    const cases: Array<[WorkRange, string, number]> = [
      ["week", "7 days", 8],
      ["month", "30 days", 31],
      ["quarter", "3 months", 14],
      ["year", "12 months", 13],
    ];
    for (const [range, label, edgeCount] of cases) {
      const radio = wrapper
        .findAll('[aria-label="Time"] [role="radio"]')
        .find((item) => item.text() === label);
      await radio?.trigger("click");
      await settle();
      expect(window.localStorage.getItem("prism:stats:range")).toBe(range);
      const lastCall = backendMock.getWorkStats.mock.calls.at(-1);
      expect(lastCall?.[1].edges).toHaveLength(edgeCount);
      const span = workSpan(range, NOW);
      expect(wrapper.get(".page-head__summary").text()).toBe(
        spanSummary(range, span, NOW, true),
      );
      expect(wrapper.get(".stats__body").text()).toContain(`20 in ${label}`);
    }
  });

  it("shows progress and dims the numbers while the span isn't covered", async () => {
    const { wrapper } = await setup({
      statuses: [
        history({ known_since: null, progress: { done: 120, total: 525 } }),
      ],
    });
    expect(wrapper.text()).toContain("Loading your past pull requests: 120 of 525");
    expect(wrapper.find(".history-notice__progress").exists()).toBe(true);
    const body = wrapper.get(".stats__body");
    expect(body.classes()).toContain("stats__body--waiting");
    expect(body.attributes("aria-busy")).toBe("true");
  });

  it("does not dim when the span is covered", async () => {
    const { wrapper } = await setup();
    expect(wrapper.text()).not.toContain("Loading your past pull requests");
    const body = wrapper.get(".stats__body");
    expect(body.classes()).not.toContain("stats__body--waiting");
    expect(body.attributes("aria-busy")).toBeUndefined();
    expect(wrapper.text()).toContain("compared with the 30 days before");
  });

  it("shows a failed load and retries, unless the sync banner already says so", async () => {
    const failing = await setup({
      statuses: [history({ known_since: null, problem: "offline" })],
    });
    expect(failing.wrapper.text()).toContain(
      "You're offline, so some of your past pull requests are missing.",
    );
    const retry = failing.wrapper.findAll("button").find((b) => b.text() === "Try again");
    expect(retry).toBeDefined();
    const callsBefore = backendMock.loadHistory.mock.calls.length;
    await retry?.trigger("click");
    await settle();
    expect(backendMock.loadHistory.mock.calls.length).toBe(callsBefore + 1);

    const banner = await setup({
      statuses: [history({ known_since: null, problem: "offline" })],
      syncStatuses: [syncStatus({ problem: "offline" })],
    });
    expect(banner.wrapper.text()).toContain("You're offline.");
    expect(banner.wrapper.text()).not.toContain("You're offline, so");
    expect(banner.wrapper.text()).toContain("Some of your past pull requests are missing.");
  });

  it("does not dim what it has when loading the rest failed", async () => {
    const { wrapper } = await setup({
      statuses: [history({ known_since: null, problem: "offline" })],
    });
    const body = wrapper.get(".stats__body");
    expect(body.classes()).not.toContain("stats__body--waiting");
    expect(body.attributes("aria-busy")).toBeUndefined();
  });

  it("shows the empty state with the time buttons still there", async () => {
    const { wrapper } = await setup({ stats: (span) => statsFor(span, { empty: true }) });
    const empty = wrapper.getComponent(PRismEmpty);
    expect(empty.props("title")).toBe("Nothing in this time");
    expect(empty.props("text")).toBe("Pull requests you open or review are counted here.");
    expect(wrapper.find(".stats__tiles").exists()).toBe(false);
    expect(wrapper.findAll(".stats-chart")).toHaveLength(0);
    expect(wrapper.findAll(".stats-table")).toHaveLength(0);
    expect(wrapper.find(".work-list").exists()).toBe(false);
    expect(wrapper.findAll('[aria-label="Time"] [role="radio"]')).toHaveLength(4);
  });

  it("shows placeholders and no zeros while nothing is known yet", async () => {
    const { wrapper } = await setup({
      statuses: [history({ known_since: null, progress: { done: 0, total: 0 } })],
      stats: (span) => statsFor(span, { empty: true }),
    });
    expect(wrapper.text()).toContain("Looking for your past pull requests");
    expect(wrapper.findAll(".stats__placeholder")).toHaveLength(8);
    expect(wrapper.findAllComponents(PRismStat)).toHaveLength(0);
    expect(wrapper.text()).not.toContain("Nothing");
  });

  it("says that there are no stats yet when loading them failed", async () => {
    const { wrapper } = await setup({
      statuses: [history({ known_since: null, problem: "offline" })],
      stats: (span) => statsFor(span, { empty: true }),
    });
    expect(wrapper.text()).toContain(
      "You're offline, so your past pull requests couldn't be loaded.",
    );
    expect(wrapper.getComponent(PRismEmpty).props("title")).toBe("No stats yet");
    expect(wrapper.findAll(".stats__placeholder")).toHaveLength(0);
  });

  it("shows no numbers before the first answer", async () => {
    const { wrapper } = await setup({ stats: () => new Promise<never>(() => undefined) });
    expect(wrapper.find(".stats__body").exists()).toBe(false);
  });

  it("shows 20 pull requests and 20 more", async () => {
    const many = Array.from({ length: 25 }, (_, index) =>
      workItem({
        number: index + 1,
        url: `https://github.com/acme/web/pull/${index + 1}`,
      }),
    );
    const { wrapper } = await setup({
      stats: (span) => statsFor(span, { merged: many }),
    });
    expect(wrapper.findAll(".work-list__row")).toHaveLength(20);
    const more = wrapper.findAll("button").find((button) => button.text() === "Show 5 more");
    expect(more).toBeDefined();
    await more?.trigger("click");
    await nextTick();
    expect(wrapper.findAll(".work-list__row")).toHaveLength(25);
  });

  it("opens a known pull request in PRism and others in the browser", async () => {
    const key: PullRequestKey = { account_id: 1, id: "PR_482" };
    backendMock.findPullRequest.mockResolvedValue(key);
    const { wrapper, router } = await setup();
    const row = wrapper.get(".work-list__row");
    const click = new MouseEvent("click", { bubbles: true, cancelable: true });
    row.element.dispatchEvent(click);
    expect(click.defaultPrevented).toBe(true);
    await settle();
    expect(router.currentRoute.value.query.pr).toBe("1:PR_482");
    expect(backendMock.openUrl).not.toHaveBeenCalled();

    await router.replace({ path: "/stats", query: {} });
    await settle();
    expect(document.activeElement).toBe(row.element);

    await row.trigger("click", { metaKey: true });
    await settle();
    expect(backendMock.openUrl).toHaveBeenCalledWith("https://github.com/acme/web/pull/482");
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("opens an unknown pull request in the browser and ignores Cmd and middle clicks for PRism", async () => {
    backendMock.findPullRequest.mockResolvedValue(null);
    const { wrapper, router } = await setup();
    const row = wrapper.get(".work-list__row");
    const click = new MouseEvent("click", { bubbles: true, cancelable: true });
    row.element.dispatchEvent(click);
    await settle();
    expect(backendMock.openUrl).toHaveBeenCalledWith("https://github.com/acme/web/pull/482");
    expect(router.currentRoute.value.query.pr).toBeUndefined();
    backendMock.findPullRequest.mockClear();
    const middle = new MouseEvent("auxclick", { bubbles: true, cancelable: true, button: 1 });
    row.element.dispatchEvent(middle);
    expect(middle.defaultPrevented).toBe(true);
    await settle();
    expect(backendMock.findPullRequest).not.toHaveBeenCalled();
  });
});
