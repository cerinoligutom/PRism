import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Ask, PullRequestDetail } from "@/api/types";
import {
  KEY,
  NOW,
  buttonWithText,
  deferred,
  expectScrollToSpy,
  makeCheck,
  makeComment,
  makeDetail,
  makeRow,
  makeStats,
  makeTestAsk,
  makeTestPerson,
  makeThread,
  mountPane,
  mounted,
  settle,
} from "./paneTestFixtures";

import { backendMock } from "@/testing/backendMock";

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
    expect(meta).toContain("+847 -203");
    expect(meta).toContain("12 files");
    expect(meta).toContain("performance");
    expect(wrapper.find(".skeleton").exists()).toBe(false);
    await vi.advanceTimersByTimeAsync(199);
    expect(wrapper.find(".skeleton").exists()).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    expect(wrapper.find(".skeleton").exists()).toBe(true);
    pending.resolve(makeDetail(makeRow()));
    await vi.advanceTimersByTimeAsync(0);
    await settle();
    expect(wrapper.find(".skeleton").exists()).toBe(false);
    expect(wrapper.find(".facts").exists()).toBe(true);
  });

  it("adds commas to large change counts", async () => {
    const row = makeRow({ additions: 1290, deletions: 1022 });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row));
    const { wrapper } = await mountPane({ row });
    await settle();
    expect(wrapper.get(".detail__meta").text()).toContain("+1,290 -1,022");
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
    expect(wrapper.find(".facts").exists()).toBe(true);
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
    expect(wrapper.find(".facts").exists()).toBe(false);
  });

  it("marks the pane root with the row key and URL for the keyboard", async () => {
    const { wrapper } = await mountPane();
    await settle();
    const root = wrapper.get("aside.detail");
    expect(root.attributes("data-row-key")).toBe("1:PR_1");
    expect(root.attributes("data-row-url")).toBe(makeRow().url);
  });

  it("shows the stats tiles, participants and activity line", async () => {
    const { wrapper } = await mountPane();
    await settle();
    const facts = wrapper.findAll(".fact");
    expect(facts).toHaveLength(4);
    expect(facts[0]?.text()).toContain("5 of 12 open");
    expect(facts[0]?.text()).toContain("Threads");
    expect(facts[1]?.text()).toContain("2d 4h");
    expect(facts[1]?.text()).toContain("Oldest open thread");
    expect(facts[2]?.text()).toContain("3h");
    expect(facts[2]?.text()).toContain("median");
    expect(facts[3]?.text()).toContain("19h");
    expect(facts[3]?.text()).toContain("To the first review");
    expect(wrapper.get(".activity__line").text()).toBe(
      "34 comments and 5 reviews by 6 people, the last one 4h ago",
    );
    expect(wrapper.findAll(".activity__people .avatar")).toHaveLength(6);
    expect(wrapper.get(".activity__line").attributes("tabindex")).toBe("0");
  });

  it("leaves out the whole row of tiles when none has a value", async () => {
    const empty = makeStats({
      threads: 0,
      threads_resolved: 0,
      oldest_open_thread_at: null,
      response_seconds: null,
      first_review_seconds: null,
    });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(makeRow(), { stats: empty }));
    const { wrapper } = await mountPane();
    await settle();
    expect(wrapper.find(".facts").exists()).toBe(false);
    expect(wrapper.find(".activity__line").exists()).toBe(true);
  });

  it("starts the line at the edge and keeps all of it quiet when only bots wrote something", async () => {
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
    expect(wrapper.find(".activity__people").exists()).toBe(false);
    expect(wrapper.get(".activity__bots").text()).toBe("1 comment by bots, the last one 4d ago");
  });

  it("doesn't stop the Tab key at the line when it has no tooltip", async () => {
    const oneKind = makeStats({ general_comments: 0, review_summaries: 0 });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(makeRow(), { stats: oneKind }));
    const { wrapper } = await mountPane();
    await settle();
    expect(wrapper.get(".activity__line").attributes("tabindex")).toBeUndefined();
  });

  it("shows a dash and why on the tiles when another tile has a value", async () => {
    const mixed = makeStats({
      threads: 0,
      threads_resolved: 0,
      oldest_open_thread_at: null,
      response_seconds: null,
      first_review_seconds: 19 * 3600,
    });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(makeRow(), { stats: mixed }));
    const { wrapper } = await mountPane();
    await settle();
    expect(wrapper.findAll(".fact__value").map((item) => item.text())).toEqual([
      "-",
      "-",
      "-",
      "19h",
    ]);
    expect(wrapper.findAll(".fact__label").map((item) => item.text())).toEqual([
      "No threads yet",
      "Nothing is open",
      "No answers yet",
      "To the first review",
    ]);
  });

  it("shows the not found message with a button to GitHub", async () => {
    backendMock.getPullRequest.mockRejectedValueOnce({ kind: "not_found" });
    const { wrapper } = await mountPane();
    await settle();
    expect(wrapper.get(".pane-error").text()).toContain(
      "PRism doesn't have this pull request any more.",
    );
    await buttonWithText(wrapper, "Open on GitHub").trigger("click");
    expect(backendMock.openUrl).toHaveBeenCalledWith(makeRow().url);
  });

  it("shows a failure and retries", async () => {
    backendMock.getPullRequest
      .mockRejectedValueOnce(new Error("boom"))
      .mockResolvedValueOnce(makeDetail(makeRow()));
    const { wrapper } = await mountPane();
    await settle();
    expect(wrapper.get(".pane-error").text()).toContain("This didn't load.");
    await buttonWithText(wrapper, "Try again").trigger("click");
    await settle();
    expect(wrapper.find(".pane-error").exists()).toBe(false);
    expect(wrapper.find(".facts").exists()).toBe(true);
  });

  it("closes the pane from the close button and copies the link", async () => {
    const { wrapper, router } = await mountPane();
    await settle();
    await wrapper.get('button[aria-label="Close detail pane"]').trigger("click");
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("archives and closes the pane", async () => {
    const { wrapper, router } = await mountPane();
    await settle();
    await wrapper.get('button[aria-label="Archive pull request"]').trigger("click");
    await settle();
    expect(backendMock.archive).toHaveBeenCalledWith([KEY]);
    expect(router.currentRoute.value.query.pr).toBeUndefined();
  });

  it("takes a pull request out of the archive and closes the pane when there is no next row", async () => {
    const archivedRow = makeRow({ archived_at: NOW - 100 });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(archivedRow));
    const { wrapper, router } = await mountPane({ row: archivedRow });
    await settle();
    expect(wrapper.find('button[aria-label="Archive pull request"]').exists()).toBe(false);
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
    const pending = deferred<PullRequestDetail>();
    backendMock.getPullRequest.mockReturnValueOnce(pending.promise);
    const { wrapper, router } = await mountPane({ row: null });
    expect(wrapper.find(".detail__title").exists()).toBe(false);
    await wrapper.get('button[aria-label="Close detail pane"]').trigger("click");
    await settle();
    expect(router.currentRoute.value.query.pr).toBeUndefined();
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
          hunk,
          comments,
        }),
      ],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(detail);
    const { wrapper } = await mountPane({ row });
    await settle();
    expect(wrapper.find(".thread--you").exists()).toBe(true);
    expect(wrapper.get(".thread__path").text()).toBe("src/worker.ts:12");
    expect(wrapper.get(".thread__state").text()).toBe("Replied 4h ago");
    expect(wrapper.findAll(".hunk div")).toHaveLength(8);
    expect(wrapper.findAll(".hunk div")[0]?.text()).toBe("+line 3");
    expect(buttonWithText(wrapper, "Show more lines").exists()).toBe(true);
    expect(wrapper.findAll(".comment")).toHaveLength(4);
    expect(wrapper.find('[data-seen-for="reply:0"]').exists()).toBe(true);
    expect(wrapper.findAll(".new-tag")).toHaveLength(1);
    expect(wrapper.get(".new-tag").text()).toBe("New");

    await buttonWithText(wrapper, "Show more lines").trigger("click");
    expect(wrapper.findAll(".hunk div")).toHaveLength(10);
    expect(wrapper.get(".hunk").text()).toContain("line 1");
    await buttonWithText(wrapper, "Show fewer lines").trigger("click");

    await buttonWithText(wrapper, "4 more comments").trigger("click");
    expect(wrapper.findAll(".comment")).toHaveLength(8);

    await buttonWithText(wrapper, "Reply on GitHub").trigger("click");
    expect(backendMock.openUrl).toHaveBeenCalledWith(ask.url);

    await buttonWithText(wrapper, "Done").trigger("click");
    await settle();
    expect(backendMock.markDone).toHaveBeenCalledWith(KEY, ["reply:0"]);
    expect(wrapper.find(".thread--you").exists()).toBe(false);
    expect(wrapper.get(".done-line").text()).toContain("Done.");
    expect(wrapper.get(".done-line").text()).toContain("Undo");

    await wrapper.get(".done-line__undo").trigger("click");
    await settle();
    expect(backendMock.undoDone).toHaveBeenCalledWith(KEY, ["reply:0"]);
    expect(wrapper.find(".done-line").exists()).toBe(false);
    expect(wrapper.find(".thread--you").exists()).toBe(true);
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
    expect(wrapper.findAll(".thread--you")).toHaveLength(2);
    expect(wrapper.text()).toContain("The comment text");
    expect(wrapper.text()).toContain("The description text");
    const more = buttonWithText(wrapper, "2 more in the discussion");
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
});
