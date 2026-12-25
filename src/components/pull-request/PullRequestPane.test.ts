import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Ask, PullRequestDetail } from "@/api/types";
import { makeTestReviewerState } from "@/lib/testFixtures";
import { useToastStore } from "@/stores/toast";
import {
  KEY,
  NOW,
  buttonWithText,
  deferred,
  expectScrollToSpy,
  makeCheck,
  makeComment,
  makeDetail,
  makeEvent,
  makeRow,
  makeStats,
  makeTestAsk,
  makeTestPerson,
  makeThread,
  mountPane,
  mounted,
  settle,
} from "./paneTestFixtures";

import { askTip } from "@/lib/tips";
import { backendMock } from "@/testing/backendMock";
import { tooltipOf } from "@/testing/tooltips";

vi.mock("@/api", async () => {
  const { backendMock } = await import("@/testing/backendMock");
  return { backend: backendMock };
});

vi.mock("@/lib/highlighter", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/lib/highlighter")>();
  return {
    ...actual,
    loadLineHighlighter: vi.fn(async () => (lines: readonly string[]) =>
      lines.map((line) => [
        {
          text: line,
          light: "#111111",
          dark: "#eeeeee",
          italic: false,
          bold: false,
          underline: false,
        },
      ]),
    ),
  };
});

describe("PullRequestPane", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.resetHandler();
    backendMock.getPullRequest.mockResolvedValue(makeDetail(makeRow()));
    backendMock.refreshPullRequest.mockResolvedValue(undefined);
    backendMock.findPullRequest.mockResolvedValue(null);
    backendMock.openUrl.mockResolvedValue(undefined);
    backendMock.archive.mockResolvedValue(undefined);
    backendMock.unarchive.mockResolvedValue(undefined);
    backendMock.markSeen.mockResolvedValue(undefined);
    backendMock.markDone.mockResolvedValue(undefined);
    backendMock.undoDone.mockResolvedValue(undefined);
    window.localStorage.clear();
  });

  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  it("shows the bar, title and meta from the row at once and then loads the detail", async () => {
    vi.useFakeTimers();
    const pending = deferred<PullRequestDetail>();
    backendMock.getPullRequest.mockReturnValueOnce(pending.promise);
    const { wrapper } = await mountPane();
    expect(wrapper.get(".detail__ref").text()).toBe("acme/web #482");
    expect(wrapper.get(".detail__title").text()).toBe("Cache GraphQL answers by cursor pair");
    const meta = wrapper.get(".detail__meta").text();
    expect(meta).toContain("Changes requested for 4h");
    expect(meta).toContain("perf/cache-pairs");
    expect(meta).toContain("main");
    expect(meta).toContain("+847");
    expect(meta).toContain("-203");
    expect(meta).toContain("12 files");
    expect(meta).toContain("performance");
    expect(wrapper.find(".skeleton").exists()).toBe(false);
    await vi.advanceTimersByTimeAsync(199);
    expect(wrapper.find(".skeleton").exists()).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    expect(wrapper.find(".skeleton").exists()).toBe(true);
    expect(wrapper.findAll(".skeleton__jump-block")).toHaveLength(4);
    expect(wrapper.find(".skeleton__gate").exists()).toBe(false);
    expect(wrapper.find(".gates").exists()).toBe(true);
    expect(wrapper.findAll(".stat")).toHaveLength(1);
    expect(wrapper.get(".stat__name").text()).toBe("Open for");
    expect(wrapper.findAll(".stat-placeholder")).toHaveLength(7);
    pending.resolve(makeDetail(makeRow()));
    await vi.advanceTimersByTimeAsync(0);
    await settle();
    expect(wrapper.find(".skeleton").exists()).toBe(false);
    expect(wrapper.find(".gates").exists()).toBe(true);
    expect(wrapper.findAll(".stat")).toHaveLength(8);
    expect(wrapper.find(".stat-placeholder").exists()).toBe(false);
  });

  it("adds commas to large change counts", async () => {
    const row = makeRow({ additions: 1290, deletions: 1022 });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row));
    const { wrapper } = await mountPane({ row });
    await settle();
    expect(wrapper.get(".detail__size .lines__added").text()).toBe("+1,290");
    expect(wrapper.get(".detail__size .lines__removed").text()).toBe("-1,022");
  });

  it("uses the row from the detail once it arrives", async () => {
    const detailRow = makeRow({ title: "Title from detail" });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(detailRow));
    const { wrapper } = await mountPane({ row: makeRow({ title: "Title from list" }) });
    await settle();
    expect(wrapper.get(".detail__title").text()).toBe("Title from detail");
  });

  it("asks GitHub once it has been open for a moment", async () => {
    vi.useFakeTimers();
    const { wrapper } = await mountPane();
    await settle();
    expect(wrapper.find(".gates").exists()).toBe(true);
    await vi.advanceTimersByTimeAsync(499);
    expect(backendMock.refreshPullRequest).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    expect(backendMock.refreshPullRequest).toHaveBeenCalledExactlyOnceWith(KEY);
  });

  it("doesn't ask GitHub about a pull request you only passed", async () => {
    vi.useFakeTimers();
    const { wrapper } = await mountPane();
    await settle();
    await vi.advanceTimersByTimeAsync(300);
    wrapper.unmount();
    await vi.advanceTimersByTimeAsync(1000);
    expect(backendMock.getPullRequest).toHaveBeenCalledTimes(1);
    expect(backendMock.refreshPullRequest).not.toHaveBeenCalled();
  });

  it("reloads on inbox-changed and never has two requests at once", async () => {
    vi.useFakeTimers();
    const first = deferred<PullRequestDetail>();
    const second = deferred<PullRequestDetail>();
    backendMock.getPullRequest.mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise);
    const { wrapper } = await mountPane();
    await settle();
    expect(backendMock.getPullRequest).toHaveBeenCalledTimes(1);
    backendMock.emitInbox();
    expect(backendMock.getPullRequest).toHaveBeenCalledTimes(1);
    first.resolve(makeDetail(makeRow()));
    await settle();
    expect(backendMock.getPullRequest).toHaveBeenCalledTimes(2);
    second.resolve(makeDetail(makeRow({ title: "Reloaded title" })));
    await settle();
    expect(wrapper.get(".detail__title").text()).toBe("Reloaded title");
    await vi.advanceTimersByTimeAsync(1000);
    expect(backendMock.refreshPullRequest).toHaveBeenCalledTimes(1);
  });

  it("ignores a detail for a different pull request", async () => {
    backendMock.getPullRequest.mockResolvedValueOnce(
      makeDetail(makeRow({ key: { account_id: 1, id: "PR_OTHER" }, title: "Wrong PR" })),
    );
    const { wrapper } = await mountPane();
    await settle();
    expect(wrapper.get(".detail__title").text()).toBe("Cache GraphQL answers by cursor pair");
    expect(wrapper.findAll(".stat")).toHaveLength(1);
    expect(wrapper.get(".stat__name").text()).toBe("Open for");
  });

  it("marks the pane root with the row key and URL for the keyboard", async () => {
    const { wrapper } = await mountPane();
    await settle();
    const root = wrapper.get("aside.detail");
    expect(root.attributes("data-row-key")).toBe("1:PR_1");
    expect(root.attributes("data-row-url")).toBe(makeRow().url);
  });

  it("shows the tiles from the row and the stats from the detail", async () => {
    const row = makeRow({
      opened_at: NOW - 3 * 86_400,
      threads: { needs_you: 3, open: 2, resolved: 7 },
      reviewers: [
        makeTestReviewerState("ben-okafor", "changes_requested", { at: NOW - 4 * 3600 }),
        makeTestReviewerState("chi", "commented", { at: NOW - 5 * 3600 }),
        makeTestReviewerState("farah-h", "pending", { at: NOW - 3 * 86_400 }),
      ],
      checks: { state: "failed", total: 31, passed: 29, failed: 2, running: 0 },
    });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row));
    const { wrapper } = await mountPane({ row });
    await settle();
    const gates = wrapper.findAll(".gate");
    expect(gates).toHaveLength(3);
    expect(gates[0]?.findAll(".key").map((key) => key.text())).toEqual([
      "3 need you",
      "2 open",
      "7 resolved",
    ]);
    expect(gates[0]?.get(".gate__head").text()).toBe("Threads7/12");
    expect(gates[1]?.get(".gate__head").text()).toBe("Reviewers0/3");
    expect(gates[2]?.get(".gate__head").text()).toBe("Checks29/31");
    expect(gates[1]?.get(".gate__text").text()).toContain("1 wants changes");
    expect(gates[2]?.get(".gate__text").text().replace(/\s+/g, " ")).toBe("2 of 31 failed");
    expect(gates[0]?.get('[role="img"]').attributes("aria-label")).toBe(
      "Threads: 3 need you, 2 open, 7 resolved",
    );
    expect(gates[1]?.get('[role="img"]').attributes("aria-label")).toContain("Reviewers:");
    expect(gates[2]?.get('[role="img"]').attributes("aria-label")).toBe("2 of 31 checks failed");
    const tiles = wrapper.findAll(".stat");
    expect(tiles).toHaveLength(8);
    const tile = (label: string) => {
      const found = tiles.find((item) => item.get(".stat__name").text() === label);
      if (found === undefined) throw new Error(`no tile ${label}`);
      return found;
    };
    expect(tile("Open for").get(".stat__value").text()).toBe("3d");
    expect(tile("First review").get(".stat__value").text()).toBe("19h");
    expect(tile("First review").get(".stat__note").text()).toBe("by chi");
    expect(tile("Answers take").get(".stat__value").text()).toBe("3h");
    expect(tile("Oldest thread").get(".stat__value").text()).toBe("2d 4h");
    expect(tile("Resolved").get(".stat__value").text()).toBe("58%");
    expect(tile("Comments").get(".stat__value").text()).toBe("34");
    expect(tile("Comments").get(".stat__note").text()).toBe("21 in threads");
    expect(tile("Reviews").get(".stat__value").text()).toBe("5");
    expect(tile("Reviews").findAll(".verdict")).toHaveLength(3);
    expect(tile("People").get(".stat__value").text()).toBe("6");
    expect(tile("People").get(".stat__note").text()).toBe("last active 4h ago");
    for (const item of tiles) expect(item.attributes("tabindex")).toBe("0");
  });

  it("renders no old mark or pill classes anywhere in the pane", async () => {
    const row = makeRow({
      threads: { needs_you: 1, open: 1, resolved: 1 },
      reviewers: [
        makeTestReviewerState("ben-okafor", "changes_requested"),
        makeTestReviewerState("chi", "approved"),
      ],
      checks: { state: "failed", total: 2, passed: 1, failed: 1, running: 0 },
    });
    const detail = makeDetail(row, {
      threads: [
        makeThread({ id: "t1", state: "needs_you" }),
        makeThread({ id: "t2", state: "open" }),
        makeThread({ id: "t3", state: "resolved" }),
      ],
      checks: [makeCheck({ outcome: "failed" }), makeCheck({ outcome: "passed" })],
      events: [makeEvent({ kind: "merged" })],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(detail);
    const { wrapper } = await mountPane({ row });
    await settle();
    const old = wrapper.findAll("[class]").filter((item) => {
      const classes = item.classes();
      return classes.includes("mark") || classes.includes("pill");
    });
    expect(old).toHaveLength(0);
  });

  it("leaves out stats without a value and keeps the rest", async () => {
    const empty = makeStats({
      oldest_open_thread_at: null,
      response_seconds: null,
      first_review_seconds: null,
      first_review_by: null,
    });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(makeRow(), { stats: empty }));
    const { wrapper } = await mountPane();
    await settle();
    expect(wrapper.find(".gates").exists()).toBe(true);
    const labels = wrapper.findAll(".stat__name").map((item) => item.text());
    expect(labels).not.toContain("Answers take");
    expect(labels).not.toContain("Oldest thread");
    expect(labels).toContain("First review");
    const first = wrapper
      .findAll(".stat")
      .find((item) => item.get(".stat__name").text() === "First review");
    expect(first?.get(".stat__value").element.textContent).toBe("-");
    expect(first?.get(".stat__note").text()).toBe("nobody yet");
  });

  it("counts bots nowhere except in the comments tooltip", async () => {
    const onlyBots = makeStats({
      thread_comments: 0,
      general_comments: 0,
      review_summaries: 0,
      reviews: 0,
      participants: [],
      bot_comments: 1,
      last_comment_at: NOW - 4 * 86_400,
    });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(makeRow(), { stats: onlyBots }));
    const { wrapper } = await mountPane();
    await settle();
    const tiles = wrapper.findAll(".stat");
    const find = (label: string) =>
      tiles.find((item) => item.get(".stat__name").text() === label);
    expect(find("Comments")?.get(".stat__value").text()).toBe("0");
    expect(find("Comments")?.get(".stat__note").text()).toBe("");
    expect(find("People")?.get(".stat__value").text()).toBe("0");
    expect(find("People")?.get(".stat__note").text()).toBe("");
  });

  it("keeps a reviews tile without verdicts as a focus stop", async () => {
    const noReviews = makeStats({ reviews: 0, approvals: 0, change_requests: 0 });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(makeRow(), { stats: noReviews }));
    const { wrapper } = await mountPane();
    await settle();
    const reviews = wrapper
      .findAll(".stat")
      .find((item) => item.get(".stat__name").text() === "Reviews");
    expect(reviews?.attributes("tabindex")).toBe("0");
    expect(reviews?.findAll(".verdict")).toHaveLength(0);
  });

  it("keeps only the stats that have a value", async () => {
    const mixed = makeStats({
      oldest_open_thread_at: null,
      response_seconds: null,
      first_review_seconds: 19 * 3600,
    });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(makeRow(), { stats: mixed }));
    const { wrapper } = await mountPane();
    await settle();
    const labels = wrapper.findAll(".stat__name").map((item) => item.text());
    expect(labels).not.toContain("Oldest thread");
    expect(labels).not.toContain("Answers take");
    const first = wrapper
      .findAll(".stat")
      .find((item) => item.get(".stat__name").text() === "First review");
    expect(first?.get(".stat__value").text()).toBe("19h");
  });

  it("shows the not found message with a button to GitHub", async () => {
    backendMock.getPullRequest.mockRejectedValueOnce({ kind: "not_found" });
    const { wrapper } = await mountPane();
    await settle();
    const error = wrapper.get(".pane-error");
    expect(error.classes()).toContain("empty");
    expect(error.attributes("role")).toBe("alert");
    expect(error.get(".empty__title").text()).toBe("PRism doesn't have this pull request any more");
    expect(wrapper.find(".gates").exists()).toBe(true);
    const button = buttonWithText(wrapper, "Open on GitHub");
    expect(button.classes()).not.toContain("btn-sm");
    await button.trigger("click");
    expect(backendMock.openUrl).toHaveBeenCalledWith(makeRow().url);
  });

  it("shows a failure and retries", async () => {
    backendMock.getPullRequest
      .mockRejectedValueOnce(new Error("boom"))
      .mockResolvedValueOnce(makeDetail(makeRow()));
    const { wrapper } = await mountPane();
    await settle();
    const error = wrapper.get(".pane-error");
    expect(error.get(".empty__title").text()).toBe("This pull request didn't load");
    const retry = buttonWithText(wrapper, "Try again");
    expect(retry.classes()).not.toContain("btn-sm");
    await retry.trigger("click");
    await settle();
    expect(wrapper.find(".pane-error").exists()).toBe(false);
    expect(wrapper.find(".gates").exists()).toBe(true);
    expect(wrapper.findAll(".stat")).toHaveLength(8);
  });

  it("keeps the tiles from the row when loading fails", async () => {
    const row = makeRow({
      threads: { needs_you: 1, open: 0, resolved: 2 },
      checks: { state: "running", total: 14, passed: 8, failed: 0, running: 6 },
    });
    backendMock.getPullRequest.mockRejectedValueOnce(new Error("boom"));
    const { wrapper } = await mountPane({ row });
    await settle();
    expect(wrapper.get(".pane-error .empty__title").text()).toBe("This pull request didn't load");
    expect(wrapper.findAll(".gate")).toHaveLength(3);
    expect(wrapper.get(".gate__text").text()).toContain("1 needs you");
    expect(wrapper.findAll(".stat")).toHaveLength(1);
  });

  it("closes the pane from the close button and copies the link", async () => {
    const { wrapper, router } = await mountPane();
    await settle();
    await wrapper.get('button[aria-label="Close"]').trigger("click");
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("archives and closes the pane", async () => {
    const { wrapper, router } = await mountPane();
    await settle();
    await wrapper.get('button[aria-label="Archive"]').trigger("click");
    await settle();
    expect(backendMock.archive).toHaveBeenCalledWith([KEY]);
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("takes a pull request out of the archive and closes the pane when there is no next row", async () => {
    const archivedRow = makeRow({ archived_at: NOW - 100 });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(archivedRow));
    const { wrapper, router } = await mountPane({ row: archivedRow });
    await settle();
    expect(wrapper.find('button[aria-label="Archive"]').exists()).toBe(false);
    await wrapper.get('button[aria-label="Take out of the archive"]').trigger("click");
    await settle();
    expect(backendMock.unarchive).toHaveBeenCalledWith([KEY]);
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("opens the pull request on GitHub from the bar", async () => {
    const { wrapper } = await mountPane();
    await settle();
    await buttonWithText(wrapper, "Open on GitHub").trigger("click");
    expect(backendMock.openUrl).toHaveBeenCalledWith(makeRow().url);
  });

  it("shows a toast when a link can't be opened", async () => {
    backendMock.openUrl.mockRejectedValueOnce(new Error("no browser"));
    const { wrapper, pinia } = await mountPane();
    await settle();
    await buttonWithText(wrapper, "Open on GitHub").trigger("click");
    await settle();
    const toast = useToastStore(pinia);
    expect(toast.toasts.at(-1)).toMatchObject({
      message: "Couldn't open the link.",
      variant: "danger",
    });
  });

  it("opens the pull request on Unravel from the bar", async () => {
    const { wrapper } = await mountPane();
    await settle();
    await wrapper.get('button[aria-label="Open on Unravel"]').trigger("click");
    expect(backendMock.openUrl).toHaveBeenCalledWith(
      "https://www.unravel.sh/acme/web/pull/482",
    );
  });

  it("makes the scroll area a named, keyboard-focusable region", async () => {
    const { wrapper } = await mountPane();
    await settle();
    const scroll = wrapper.get(".detail__scroll");
    expect(scroll.attributes("tabindex")).toBe("0");
    expect(scroll.attributes("data-pane-scroll")).toBe("");
    expect(scroll.attributes("role")).toBe("region");
    expect(scroll.attributes("aria-label")).toBe("Cache GraphQL answers by cursor pair");
  });

  it("leaves the shell shortcuts alone while the focus is in the pane", async () => {
    const ask = makeTestAsk({
      key: "reply:0",
      kind: "reply",
      is_new: true,
      thread: "t1",
      comment: "c1",
      path: "src/worker.ts",
      line: 12,
    });
    const row = makeRow({ asks: [ask], is_new: true });
    const detail = makeDetail(row, {
      threads: [
        makeThread({
          id: "t1",
          ask: "reply:0",
          state: "needs_you",
        }),
      ],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(detail);
    const { wrapper, router } = await mountPane({ row });
    await settle();
    const scroll = wrapper.get(".detail__scroll").element;
    (scroll as HTMLElement).focus();
    for (const key of ["Escape", "j", "k", "o", "u", "d", "e"]) {
      scroll.dispatchEvent(
        new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }),
      );
      window.dispatchEvent(
        new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }),
      );
    }
    expect(router.currentRoute.value.query.pr).toBe("1:PR_1");
    expect(backendMock.archive).not.toHaveBeenCalled();
    expect(backendMock.markDone).not.toHaveBeenCalled();
    expect(backendMock.openUrl).not.toHaveBeenCalled();
  });

  it("can be closed before anything about the pull request is known", async () => {
    vi.useFakeTimers();
    const pending = deferred<PullRequestDetail>();
    backendMock.getPullRequest.mockReturnValueOnce(pending.promise);
    const { wrapper, router } = await mountPane({ row: null });
    expect(wrapper.find(".detail__title").exists()).toBe(false);
    await vi.advanceTimersByTimeAsync(200);
    expect(wrapper.findAll(".skeleton__gate")).toHaveLength(3);
    expect(wrapper.findAll(".skeleton__group")).toHaveLength(2);
    expect(wrapper.findAll(".skeleton .stat-placeholder")).toHaveLength(8);
    await wrapper.get('button[aria-label="Close"]').trigger("click");
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("shows Esc on the close button", async () => {
    const { wrapper } = await mountPane();
    await settle();
    const close = wrapper.get('button[aria-label="Close"]');
    expect(close.attributes("aria-keyshortcuts")).toBe("Esc");
  });
});

describe("PullRequestPane conversations", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.resetHandler();
    backendMock.refreshPullRequest.mockResolvedValue(undefined);
    backendMock.openUrl.mockResolvedValue(undefined);
    backendMock.markSeen.mockResolvedValue(undefined);
    backendMock.markDone.mockResolvedValue(undefined);
    backendMock.undoDone.mockResolvedValue(undefined);
  });

  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  it("renders a thread ask with a hunk, folded comments, New, Reply and Done", async () => {
    const ask: Ask = makeTestAsk({
      key: "reply:0",
      kind: "reply",
      person: makeTestPerson("ben-okafor"),
      at: NOW - 4 * 3600,
      is_new: true,
      thread: "t1",
      comment: "c8",
      path: "src/worker.ts",
      line: 12,
      excerpt: "What happens on retry?",
      url: "https://github.com/acme/web/pull/1#ask",
    });
    const comments = Array.from({ length: 8 }, (_, index) =>
      makeComment({
        id: `c${index + 1}`,
        html: `<p>Comment ${index + 1}</p>`,
        is_new: index === 7,
      }),
    );
    const hunk = Array.from({ length: 10 }, (_, index) => `+line ${index + 1}`).join("\n");
    const row = makeRow({ asks: [ask], is_new: true });
    const detail = makeDetail(row, {
      threads: [
        makeThread({
          id: "t1",
          ask: "reply:0",
          state: "needs_you",
          is_outdated: true,
          hunk,
          comments,
        }),
      ],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(detail);
    const { wrapper } = await mountPane({ row });
    await settle();
    expect(wrapper.find(".thread.ask-card").exists()).toBe(true);
    expect(wrapper.find(".ask-mark--lg").exists()).toBe(true);
    expect(wrapper.get(".ask-card__title").text()).toBe("src/worker.ts:12");
    expect(wrapper.get(".ask-card__title").classes()).toContain("ask-card__title--path");
    expect(wrapper.get(".ask-card__side").text()).toMatch(/^Outdated\s*Replied 4h ago$/);
    expect(wrapper.findAll(".hunk div")).toHaveLength(8);
    expect(wrapper.findAll(".hunk div")[0]?.text()).toBe("+line 3");
    expect(buttonWithText(wrapper, "Show 2 more lines").exists()).toBe(true);
    expect(wrapper.findAll(".comment")).toHaveLength(4);
    expect(wrapper.find('[data-seen-for="reply:0"]').exists()).toBe(true);
    expect(wrapper.findAll(".new-tag")).toHaveLength(1);
    expect(wrapper.get(".new-tag").text()).toBe("New");

    await buttonWithText(wrapper, "Show 2 more lines").trigger("click");
    expect(wrapper.findAll(".hunk div")).toHaveLength(10);
    expect(wrapper.get(".hunk").text()).toContain("line 1");
    await buttonWithText(wrapper, "Show fewer lines").trigger("click");
    expect(wrapper.findAll(".hunk div")).toHaveLength(8);

    const moreComments = buttonWithText(wrapper, "Show 4 more comments");
    await moreComments.trigger("click");
    expect(wrapper.findAll(".comment")).toHaveLength(8);
    const fewerComments = buttonWithText(wrapper, "Show fewer comments");
    expect(fewerComments.classes()).toContain("text-button");
    expect(fewerComments.element).toBe(moreComments.element);
    await fewerComments.trigger("click");
    expect(wrapper.findAll(".comment")).toHaveLength(4);
    expect(buttonWithText(wrapper, "Show 4 more comments").exists()).toBe(true);

    await buttonWithText(wrapper, "Reply on GitHub").trigger("click");
    expect(backendMock.openUrl).toHaveBeenCalledWith(ask.url);

    await buttonWithText(wrapper, "Done").trigger("click");
    await settle();
    expect(backendMock.markDone).toHaveBeenCalledWith(KEY, ["reply:0"]);
    expect(wrapper.find(".thread.ask-card").exists()).toBe(true);

    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(makeRow({ asks: [] })));
    backendMock.emitInbox();
    await settle();
    expect(wrapper.find(".thread.ask-card").exists()).toBe(false);
    expect(wrapper.find(".done-line").exists()).toBe(false);
  });

  it("drops Needs you for the waiting line after the last card is done, and Undo brings it back", async () => {
    const ask = makeTestAsk({
      key: "reply:0",
      kind: "reply",
      person: makeTestPerson("ben-okafor"),
      at: NOW - 4 * 3600,
      thread: "t1",
      comment: "c1",
    });
    const row = makeRow({ asks: [ask], is_new: true });
    const first = makeDetail(row, {
      threads: [makeThread({ id: "t1", ask: "reply:0", state: "needs_you" })],
    });
    const afterDone = makeDetail(
      makeRow({ asks: [], is_new: false, section: "waiting", waiting: [] }),
      { threads: [] },
    );
    backendMock.getPullRequest
      .mockResolvedValueOnce(first)
      .mockResolvedValueOnce(afterDone)
      .mockResolvedValueOnce(first);
    const { wrapper, pinia } = await mountPane({ row });
    await settle();
    expect(wrapper.find(".ask-card").exists()).toBe(true);
    expect(wrapper.findAll(".jump a").some((link) => link.text().startsWith("Needs you"))).toBe(true);

    await buttonWithText(wrapper, "Done").trigger("click");
    await settle();
    backendMock.emitInbox();
    await settle();
    expect(wrapper.find(".ask-card").exists()).toBe(false);
    expect(wrapper.text()).not.toContain("Needs you");
    expect(wrapper.find(".waiting-block .waiting").exists()).toBe(true);
    expect(wrapper.findAll(".jump a").some((link) => link.text().startsWith("Needs you"))).toBe(false);

    const toast = useToastStore(pinia);
    expect(toast.toasts.at(-1)?.action?.label).toBe("Undo");
    toast.runLatestAction();
    await settle();
    expect(backendMock.undoDone).toHaveBeenCalledWith(KEY, ["reply:0"]);
    backendMock.emitInbox();
    await settle();
    expect(wrapper.find(".ask-card").exists()).toBe(true);
    expect(wrapper.find(".waiting-block").exists()).toBe(false);
    const needsYou = wrapper
      .findAll(".jump a")
      .find((link) => link.text().startsWith("Needs you"));
    expect(needsYou?.attributes("aria-label")).toBe("Needs you, 1");
    expect(needsYou?.get(".n").text()).toBe("1");
  });

  it("keeps the New tag after a reload that marks the comment seen", async () => {
    const ask = makeTestAsk({
      key: "reply:0",
      kind: "reply",
      thread: "t1",
      comment: "c1",
      is_new: true,
    });
    const row = makeRow({ asks: [ask], is_new: true });
    const first = makeDetail(row, {
      threads: [
        makeThread({
          id: "t1",
          ask: "reply:0",
          state: "needs_you",
          comments: [makeComment({ id: "c1", is_new: true, html: "<p>New comment</p>" })],
        }),
      ],
    });
    const second = makeDetail(row, {
      threads: [
        makeThread({
          id: "t1",
          ask: "reply:0",
          state: "needs_you",
          comments: [makeComment({ id: "c1", is_new: false, html: "<p>New comment</p>" })],
        }),
      ],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(first).mockResolvedValueOnce(second);
    const { wrapper } = await mountPane({ row });
    await settle();
    expect(wrapper.find(".new-tag").exists()).toBe(true);
    backendMock.emitInbox();
    await settle();
    expect(wrapper.find(".new-tag").exists()).toBe(true);
  });

  it("renders a conversation outside threads with its comment, count link and description", async () => {
    const discussionAsk = makeTestAsk({
      key: "follow_up:0",
      kind: "follow_up",
      person: makeTestPerson("chi"),
      at: NOW - 5 * 3600,
      thread: null,
      comment: "s1",
      count: 3,
      excerpt: "Happy to help",
    });
    const descriptionAsk = makeTestAsk({
      key: "mention:1",
      kind: "mention",
      person: makeTestPerson("ben-okafor"),
      at: NOW - 6 * 3600,
      thread: null,
      comment: null,
    });
    const row = makeRow({ asks: [discussionAsk, descriptionAsk] });
    const detail = makeDetail(row, {
      description: "<p>The description text</p>",
      stream: [
        {
          kind: "comment",
          review: null,
          comment: makeComment({ id: "s1", author: makeTestPerson("chi"), html: "<p>The comment text</p>" }),
        },
      ],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(detail);
    const scrollSpy = expectScrollToSpy();
    const { wrapper } = await mountPane({ row });
    await settle();
    expect(wrapper.findAll(".ask-card")).toHaveLength(2);
    expect(wrapper.text()).toContain("The comment text");
    expect(wrapper.text()).toContain("The description text");
    expect(wrapper.findAll(".ask-card__title").map((title) => title.text())).toContain("Discussion");
    const more = buttonWithText(wrapper, "2 more in the discussion");
    expect(more.classes()).toContain("text-button");
    expect(more.classes()).toContain("discussion-more");
    await more.trigger("click");
    expect(scrollSpy).toHaveBeenCalled();
    expect(wrapper.find('#discussion').exists()).toBe(true);
  });

  it("shows a notice card for every other kind of ask", async () => {
    const asks: Ask[] = [
      makeTestAsk({ key: "review_requested:0", kind: "review_requested", person: makeTestPerson("emeka") }),
      makeTestAsk({ key: "unsubmitted_review:1", kind: "unsubmitted_review", person: null }),
      makeTestAsk({
        key: "checks_failed:2",
        kind: "checks_failed",
        person: null,
        count: 2,
        names: ["integration (postgres)", "lint"],
      }),
      makeTestAsk({
        key: "changes_requested:3",
        kind: "changes_requested",
        person: makeTestPerson("farah-h"),
        excerpt: "Short excerpt",
      }),
      makeTestAsk({
        key: "ready:4",
        kind: "ready",
        person: makeTestPerson("ada"),
        names: ["ada", "ben-okafor"],
        excerpt: "Nice work",
      }),
      makeTestAsk({ key: "conflicts:5", kind: "conflicts", person: null }),
    ];
    const row = makeRow({ asks, base_branch: "main" });
    const detail = makeDetail(row, {
      checks: [makeCheck()],
      stream: [
        {
          kind: "review",
          review: "changes_requested",
          comment: makeComment({
            id: "r1",
            author: makeTestPerson("farah-h"),
            html: "<p>The whole review text is here.</p>",
          }),
        },
      ],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(detail);
    const scrollSpy = expectScrollToSpy();
    const { wrapper } = await mountPane({ row });
    await settle();
    const text = wrapper.text();
    expect(text).toContain("emeka asked you to review");
    expect(tooltipOf(wrapper, ".ask-card .ask-mark")).toMatchObject({
      ...askTip("review_requested", asks[0]?.is_new === true ? "new" : "seen"),
      side: "left",
      disabled: false,
    });
    expect(text).toContain("You haven't submitted your review");
    expect(text).toContain("2 checks failed");
    expect(text).toContain("integration (postgres), lint");
    expect(text).toContain("farah-h requested changes");
    expect(text).toContain("The whole review text is here.");
    expect(text).toContain("Approved by ada and ben-okafor");
    expect(text).toContain("Conflicts with main");
    const labels = wrapper
      .findAll(".notice button")
      .map((button) => button.text());
    expect(labels).toContain("Review on GitHub");
    expect(labels).toContain("Finish it on GitHub");
    expect(labels).toContain("See the checks");
    expect(labels).toContain("Open on GitHub");
    expect(labels).toContain("Merge on GitHub");
    await buttonWithText(wrapper, "See the checks").trigger("click");
    expect(scrollSpy).toHaveBeenCalled();
  });

  it("words state asks with for, started or no time instead of ago", async () => {
    const asks: Ask[] = [
      makeTestAsk({ key: "conflicts:0", kind: "conflicts", at: NOW - 2 * 86_400 }),
      makeTestAsk({ key: "ready:1", kind: "ready", at: NOW - 3600, names: [] }),
      makeTestAsk({ key: "unsubmitted_review:2", kind: "unsubmitted_review", at: NOW - 3 * 3600 }),
      makeTestAsk({ key: "behind:3", kind: "behind", at: NOW - 8 * 3600 }),
      makeTestAsk({ key: "blocked:4", kind: "blocked", at: NOW - 8 * 3600 }),
    ];
    const row = makeRow({ asks, base_branch: "main" });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row));
    const { wrapper } = await mountPane({ row });
    await settle();
    const notices = wrapper.findAll(".notice");
    expect(notices).toHaveLength(5);
    expect(notices[0]?.text()).toContain("Conflicts with main for 2d");
    expect(notices[1]?.text()).toContain("Ready to merge for 1h");
    expect(notices[2]?.text()).toContain("You haven't submitted your review, started 3h ago");
    expect(notices[3]?.text()).toContain("Out of date with main");
    expect(notices[3]?.text()).not.toContain("8h");
    expect(notices[4]?.text()).toContain("A branch rule blocks the merge");
    expect(notices[4]?.text()).not.toContain("8h");
  });

  it("shows the age of a card's ask in amber when it is old", async () => {
    const threadAsk = makeTestAsk({
      key: "reply:0",
      kind: "reply",
      person: makeTestPerson("ben-okafor"),
      at: NOW - 8 * 86_400,
      thread: "t1",
      comment: "c1",
      path: "src/worker.ts",
      line: 12,
    });
    const noticeAsk = makeTestAsk({
      key: "ready:1",
      kind: "ready",
      at: NOW - 8 * 86_400,
      is_new: false,
    });
    const discussionAsk = makeTestAsk({
      key: "follow_up:2",
      kind: "follow_up",
      at: NOW - 8 * 86_400,
      thread: null,
      comment: "s1",
      excerpt: "Hello",
    });
    const row = makeRow({ asks: [threadAsk, noticeAsk, discussionAsk] });
    backendMock.getPullRequest.mockResolvedValueOnce(
      makeDetail(row, {
        threads: [makeThread({ id: "t1", ask: "reply:0", state: "needs_you" })],
      }),
    );
    const { wrapper } = await mountPane({ row });
    await settle();
    const cards = wrapper.findAll(".ask-card");
    expect(cards).toHaveLength(3);
    for (const card of cards) {
      expect(card.find(".age--old").exists()).toBe(true);
      expect(card.find(".age__clock").exists()).toBe(true);
    }
    expect(wrapper.text()).toContain("more than a week");
  });
});
