import { nextTick } from "vue";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import PRismCheckSign from "@/components/ui/PRismCheckSign.vue";
import { makeTestReviewerState } from "@/lib/testFixtures";
import {
  KEY,
  NOW,
  buttonWithText,
  expectScrollToSpy,
  makeCheck,
  makeComment,
  makeDetail,
  makeEvent,
  makeRow,
  makeTestAsk,
  makeTestPerson,
  makeThread,
  mountPane,
  mounted,
  settle,
} from "./paneTestFixtures";

import { checkTip } from "@/lib/tips";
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

function mockInitialGeometry(options: {
  readonly container: { readonly top: number; readonly height: number };
  readonly jump: number;
  readonly sectionTop: number;
  readonly cardKey: string;
  readonly cardTop: number;
  readonly cardHeight: number;
}): void {
  const original = HTMLElement.prototype.getBoundingClientRect;
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (
    this: HTMLElement,
  ) {
    if (this.classList.contains("detail__scroll")) {
      return new DOMRect(0, options.container.top, 800, options.container.height);
    }
    if (this.classList.contains("jump")) {
      return new DOMRect(0, options.container.top + 20, 800, options.jump);
    }
    if (this.matches("[data-jump-section]")) {
      return new DOMRect(0, options.sectionTop, 800, 60);
    }
    if (this.matches(`[data-ask-key="${options.cardKey}"]`)) {
      return new DOMRect(0, options.cardTop, 600, options.cardHeight);
    }
    if (this.matches("[data-ask-key]")) {
      return new DOMRect(0, options.sectionTop + 80, 600, 80);
    }
    return original.call(this);
  });
}

describe("PullRequestPane threads, discussion and side blocks", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.resetHandler();
    backendMock.refreshPullRequest.mockResolvedValue(undefined);
    backendMock.openUrl.mockResolvedValue(undefined);
    backendMock.markSeen.mockResolvedValue(undefined);
  });

  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  it("folds open and resolved threads and unfolds them into cards", async () => {
    const row = makeRow();
    const detail = makeDetail(row, {
      threads: [
        makeThread({ id: "t-open", state: "open", path: "src/a.ts", line: 1, is_outdated: true }),
        makeThread({ id: "t-resolved", state: "resolved", path: "src/b.ts", line: 2 }),
      ],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(detail);
    const { wrapper } = await mountPane({ row });
    await settle();
    expect(wrapper.text()).toContain("Open threads");
    expect(wrapper.find(".thread-line").exists()).toBe(true);
    expect(wrapper.text()).not.toContain("Resolved by");
    const resolvedToggle = buttonWithText(wrapper, "Resolved threads");
    expect(resolvedToggle.attributes("aria-expanded")).toBe("false");
    await resolvedToggle.trigger("click");
    expect(resolvedToggle.attributes("aria-expanded")).toBe("true");
    expect(wrapper.findAll(".thread-line")).toHaveLength(2);
    const firstLine = wrapper.findAll(".thread-line")[0];
    expect(firstLine?.attributes("aria-expanded")).toBe("false");
    expect(firstLine?.get(".thread-line__side").text().startsWith("Outdated")).toBe(true);
    await firstLine?.trigger("click");
    expect(firstLine?.attributes("aria-expanded")).toBe("true");
    expect(firstLine?.get(".thread-line__state").text()).toBe("Open");
    expect(firstLine?.get(".thread-line__side").text().startsWith("Outdated")).toBe(true);
    expect(firstLine?.get(".thread-line__text").text()).not.toContain("Hello");
    expect(wrapper.find(".thread").exists()).toBe(true);
    expect(wrapper.find(".thread__head").exists()).toBe(false);
    expect(wrapper.find(".threads-list .thread-item__card").exists()).toBe(true);
    expect(wrapper.find(".ask-foot").text()).toContain("Reply on GitHub");
    expect(wrapper.find(".ask-foot").text()).not.toContain("Done");
  });

  it("explains the signs of a folded thread on hover", async () => {
    const row = makeRow();
    const comments = [makeComment({ id: "c1" }), makeComment({ id: "c2" })];
    const threads = [
      makeThread({ id: "t-open", state: "open", comments }),
      makeThread({ id: "t-resolved", state: "resolved", resolved_by: makeTestPerson("ada") }),
    ];
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row, { threads }));
    const { wrapper } = await mountPane({ row });
    await settle();
    await buttonWithText(wrapper, "Resolved threads").trigger("click");
    const [open, resolved] = wrapper.findAll(".thread-line");
    if (open === undefined || resolved === undefined) throw new Error("No threads");
    expect(tooltipOf(open, ".thread-line__icon").disabled).toBe(true);
    await open.trigger("mouseenter");
    expect(tooltipOf(open, ".thread-line__icon")).toMatchObject({
      text: "Open: it waits for someone else.",
      side: "left",
      disabled: false,
    });
    expect(tooltipOf(open, ".thread-line__count")).toMatchObject({ text: "2 comments", disabled: false });
    await resolved.trigger("mouseenter");
    expect(tooltipOf(resolved, ".thread-line__icon").text).toBe("Resolved by ada");
  });

  it("says how several open threads are sorted, and leaves their age to the stats", async () => {
    const row = makeRow();
    const openedHoursAgo = (hours: number) => [
      makeComment({ at: Math.floor(Date.now() / 1000) - hours * 3600 }),
    ];
    const detail = makeDetail(row, {
      threads: [
        makeThread({ id: "t-needs", state: "needs_you", comments: openedHoursAgo(30) }),
        makeThread({ id: "t-old", state: "open", comments: openedHoursAgo(6) }),
        makeThread({ id: "t-new", state: "open", comments: openedHoursAgo(5) }),
      ],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(detail);
    const { wrapper } = await mountPane({ row });
    await settle();
    expect(wrapper.get("#open-threads-title").text()).toContain("Oldest first");
    expect(wrapper.get("#open-threads-title").text()).not.toContain("opened");
  });

  it("folds bot comments and colours review states in the discussion", async () => {
    const row = makeRow();
    const detail = makeDetail(row, {
      description: "<p>A description</p>",
      stream: [
        {
          kind: "comment",
          review: null,
          comment: makeComment({
            id: "bot-1",
            author: makeTestPerson("renovate", true),
            html: "<p>Bot body text</p>",
          }),
        },
        {
          kind: "review",
          review: "changes_requested",
          comment: makeComment({
            id: "review-1",
            author: makeTestPerson("farah-h"),
            html: "<p>Please fix this</p>",
          }),
        },
        {
          kind: "review",
          review: "approved",
          comment: makeComment({
            id: "review-2",
            author: makeTestPerson("ada"),
            html: "<p>Looks good</p>",
          }),
        },
      ],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(detail);
    const { wrapper } = await mountPane({ row });
    await settle();
    const botToggle = wrapper.get(".comment__head--bot");
    const botComment = () =>
      wrapper
        .findAll(".thread--discussion .comment")
        .find((comment) => comment.find(".comment__head--bot").exists());
    expect(botToggle.attributes("aria-expanded")).toBe("false");
    expect(botToggle.text()).toContain("Bot body text");
    expect(botToggle.find(".line-chevron").exists()).toBe(true);
    expect(botToggle.element.lastElementChild?.classList.contains("line-chevron")).toBe(true);
    expect(botComment()?.find(".comment__body").exists()).toBe(false);
    await botToggle.trigger("click");
    expect(botToggle.attributes("aria-expanded")).toBe("true");
    expect(botToggle.element.lastElementChild?.classList.contains("line-chevron")).toBe(true);
    expect(botComment()?.find(".comment__body").text()).toContain("Bot body text");
    await botToggle.trigger("click");
    expect(botComment()?.find(".comment__body").exists()).toBe(false);
    expect(wrapper.text()).toContain("requested changes");
    expect(wrapper.text()).toContain("approved");
    expect(wrapper.find(".comment__review.tone--stop").exists()).toBe(true);
    expect(wrapper.find(".comment__review.tone--go").exists()).toBe(true);
  });

  it("folds a run of bot comments into one line and unfolds it", async () => {
    const row = makeRow();
    const detail = makeDetail(row, {
      stream: [
        {
          kind: "comment",
          review: null,
          comment: makeComment({
            id: "person-1",
            author: makeTestPerson("chi"),
            html: "<p>First person</p>",
          }),
        },
        ...["a", "b", "c"].map((id, index) => ({
          kind: "comment" as const,
          review: null,
          comment: makeComment({
            id: `bot-${id}`,
            author: makeTestPerson(index === 2 ? "coderabbit" : "renovate", true),
            html: `<p>Bot ${id}</p>`,
          }),
        })),
        {
          kind: "comment",
          review: null,
          comment: makeComment({
            id: "person-2",
            author: makeTestPerson("ben-okafor"),
            html: "<p>Last person</p>",
          }),
        },
      ],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(detail);
    const { wrapper } = await mountPane({ row });
    await settle();
    const line = wrapper.get(".stream-group__line");
    expect(line.attributes("aria-expanded")).toBe("false");
    expect(line.text()).toContain("3 comments by renovate and coderabbit");
    expect(wrapper.findAll(".stream-group .comment")).toHaveLength(0);
    await line.trigger("click");
    expect(line.attributes("aria-expanded")).toBe("true");
    expect(wrapper.findAll(".stream-group .comment")).toHaveLength(3);
    await line.trigger("click");
    expect(wrapper.findAll(".stream-group .comment")).toHaveLength(0);
  });

  it("groups timeline commits and unfolds them", async () => {
    const commits = Array.from({ length: 5 }, (_, index) =>
      makeEvent({
        at: NOW - 5000 + index * 100,
        actor: makeTestPerson("ada"),
        text: `Commit number ${index + 1}`,
      }),
    );
    const row = makeRow();
    backendMock.getPullRequest.mockResolvedValueOnce(
      makeDetail(row, { events: commits }),
    );
    const { wrapper } = await mountPane({ row });
    await settle();
    const group = buttonWithText(wrapper, "5 commits by ada");
    expect(group.attributes("aria-expanded")).toBe("false");
    expect(group.classes()).toContain("tone--quiet");
    expect(group.find(".event__sign").exists()).toBe(true);
    expect(wrapper.text()).not.toContain("Commit number 1");
    await group.trigger("click");
    expect(group.attributes("aria-expanded")).toBe("true");
    expect(wrapper.text()).toContain("Commit number 1");
  });

  it("gives timeline events their coloured sign and icon", async () => {
    const events = [
      makeEvent({ kind: "marked_draft", at: NOW - 5000, text: null }),
      makeEvent({ kind: "closed", at: NOW - 4000, text: null }),
      makeEvent({ kind: "merged", at: NOW - 3000, text: null }),
    ];
    const row = makeRow({ reviewers: [] });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row, { events }));
    const { wrapper } = await mountPane({ row });
    await settle();
    const lines = wrapper.findAll(".event");
    expect(lines[0]?.classes()).toContain("tone--go");
    expect(lines[1]?.classes()).toContain("tone--quiet");
    expect(lines[1]?.find(".event__sign .lucide-git-pull-request-draft").exists()).toBe(true);
    expect(lines[2]?.classes()).toContain("tone--stop");
    expect(lines[2]?.find(".event__sign .lucide-git-pull-request-closed").exists()).toBe(true);
    expect(lines[3]?.classes()).toContain("tone--merged");
  });

  it("hides early timeline lines behind Show earlier", async () => {
    const events = Array.from({ length: 16 }, (_, index) =>
      makeEvent({
        at: NOW - 5000 + index * 100,
        kind: "committed",
        actor: makeTestPerson(`user${index}`),
        text: `Commit ${index}`,
      }),
    );
    const row = makeRow();
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row, { events }));
    const { wrapper } = await mountPane({ row });
    await settle();
    const more = buttonWithText(wrapper, "Show 2 earlier");
    expect(more.classes()).toContain("text-button");
    expect(wrapper.text()).not.toContain("Commit 0");
    await more.trigger("click");
    expect(wrapper.text()).toContain("Commit 0");
    const fewer = buttonWithText(wrapper, "Show fewer");
    expect(fewer.classes()).toContain("text-button");
    expect(fewer.attributes("aria-expanded")).toBe("true");
    await fewer.trigger("click");
    expect(wrapper.text()).not.toContain("Commit 0");
    expect(buttonWithText(wrapper, "Show 2 earlier").exists()).toBe(true);
  });

  it("lists failed checks first, running second and unfolds passed ones", async () => {
    const row = makeRow({
      checks: { state: "failed", total: 4, passed: 2, failed: 1, running: 1 },
    });
    const checks = [
      makeCheck({ name: "test one", outcome: "passed" }),
      makeCheck({ name: "lint", workflow: "CI", outcome: "failed" }),
      makeCheck({ name: "test two", outcome: "passed" }),
      makeCheck({ name: "build", outcome: "running", finished_at: null }),
    ];
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row, { checks }));
    const { wrapper } = await mountPane({ row });
    await settle();
    const rows = wrapper.findAll(".check");
    expect(rows[0]?.text()).toContain("CI / lint");
    expect(rows[1]?.text()).toContain("build");
    const toggle = buttonWithText(wrapper, "2 passed");
    expect(toggle.attributes("aria-expanded")).toBe("false");
    expect(wrapper.text()).not.toContain("test one");
    await toggle.trigger("click");
    expect(toggle.attributes("aria-expanded")).toBe("true");
    expect(wrapper.text()).toContain("test one");
    await buttonWithText(wrapper, "lint").trigger("click");
    expect(backendMock.openUrl).toHaveBeenCalledWith(checks[1]?.url);
  });

  it("tells skipped checks from passed ones", async () => {
    const row = makeRow({
      checks: { state: "passed", total: 3, passed: 3, failed: 0, running: 0 },
    });
    const checks = [
      makeCheck({ name: "lint", outcome: "passed" }),
      makeCheck({ name: "visual tests", outcome: "skipped" }),
      makeCheck({ name: "deploy", outcome: "skipped" }),
    ];
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row, { checks }));
    const { wrapper } = await mountPane({ row });
    await settle();
    await buttonWithText(wrapper, "1 passed, 2 skipped").trigger("click");
    const lines = wrapper.findAll(".check time").map((time) => time.text());
    expect(lines.slice(1)).toEqual(["Skipped", "Skipped"]);
    expect(lines[0]).not.toBe("Skipped");
  });

  it("shows a cross, a ring, a tick and a dash for failed, running, passed and skipped checks", async () => {
    const row = makeRow({
      checks: { state: "failed", total: 4, passed: 2, failed: 1, running: 1 },
    });
    const checks = [
      makeCheck({ name: "lint", outcome: "failed" }),
      makeCheck({ name: "build", outcome: "running", finished_at: null }),
      makeCheck({ name: "test", outcome: "passed" }),
      makeCheck({ name: "visual", outcome: "skipped" }),
    ];
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row, { checks }));
    const { wrapper } = await mountPane({ row });
    await settle();
    const rows = wrapper.findAll(".check");
    expect(rows[0]?.findComponent(PRismCheckSign).props()).toMatchObject({
      state: "failed",
      size: 14,
    });
    expect(rows[1]?.findComponent(PRismCheckSign).props()).toMatchObject({
      state: "running",
      size: 14,
    });
    expect(rows[2]?.findComponent(PRismCheckSign).props()).toMatchObject({
      state: "passed",
      size: 14,
    });
    await buttonWithText(wrapper, "1 passed, 1 skipped").trigger("click");
    const expanded = wrapper.findAll(".check").slice(3);
    expect(expanded[0]?.findComponent(PRismCheckSign).props()).toMatchObject({
      state: "passed",
      size: 14,
    });
    expect(expanded[1]?.findComponent(PRismCheckSign).props()).toMatchObject({
      state: "skipped",
      size: 14,
    });
  });

  it("explains the sign of every check, and the bar beside the heading", async () => {
    const row = makeRow({
      checks: { state: "failed", total: 8, passed: 3, failed: 3, running: 2 },
    });
    const outcomes = [
      "failed",
      "action_required",
      "cancelled",
      "running",
      "queued",
      "passed",
      "neutral",
      "skipped",
    ] as const;
    const checks = outcomes.map((outcome) => makeCheck({ name: outcome, outcome }));
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row, { checks }));
    const { wrapper } = await mountPane({ row });
    await settle();
    await buttonWithText(wrapper, "2 passed, 1 skipped").trigger("click");
    const line = (name: string) => {
      const found = wrapper
        .findAll(".check:not(.check--toggle)")
        .find((check) => check.find(".check__label").text().endsWith(name));
      if (found === undefined) throw new Error(`No check ${name}`);
      return found;
    };
    for (const outcome of outcomes) {
      expect(tooltipOf(line(outcome), ".check-sign")).toMatchObject({
        ...checkTip(outcome),
        side: "left",
        disabled: false,
      });
    }
    expect(line("queued").findComponent(PRismCheckSign).props("state")).toBe("none");
    expect(line("neutral").findComponent(PRismCheckSign).props("state")).toBe("skipped");
    expect(tooltipOf(wrapper, ".checks-meter").text).toBe(
      "3 of 8 checks failed, 2 are still running",
    );
  });

  it("colours each reviewer word by the verdict", async () => {
    const row = makeRow({
      reviewers: [
        makeTestReviewerState("ada", "approved"),
        makeTestReviewerState("ben-okafor", "changes_requested"),
        makeTestReviewerState("chi", "commented"),
        makeTestReviewerState("dana-k", "pending"),
      ],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row));
    const { wrapper } = await mountPane({ row });
    await settle();
    const words = wrapper.findAll(".people__row .people__word");
    expect(words).toHaveLength(4);
    expect(words[0]?.classes()).toContain("tone--go");
    expect(words[1]?.classes()).toContain("tone--stop");
    expect(words[2]?.classes()).toContain("tone--review");
    expect(words[3]?.classes().some((name) => name.startsWith("tone--"))).toBe(false);
  });

  it("shows waiting when there are no asks", async () => {
    const row = makeRow({
      asks: [],
      waiting: [
        {
          kind: "review",
          since: NOW - 86_400,
          reviewers: [{ kind: "person", name: "emeka", avatar_url: null }],
          done: 0,
          total: 0,
        },
      ],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row));
    const { wrapper } = await mountPane({ row });
    await settle();
    expect(wrapper.text()).not.toContain("Needs you");
    const waiting = wrapper.get(".waiting-block .waiting");
    expect(waiting.text()).toContain("Waiting for emeka");
    expect(waiting.get(".age").text()).toBe("1d");
  });

  it("shows the empty waiting line for a pull request that waits without an item", async () => {
    const row = makeRow({ asks: [], section: "waiting", waiting: [] });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row));
    const { wrapper } = await mountPane({ row });
    await settle();
    expect(wrapper.text()).not.toContain("Needs you");
    expect(wrapper.get(".waiting-block .waiting").text()).toBe(
      "GitHub is still working out whether it can be merged",
    );
    expect(wrapper.find(".waiting-block .age").exists()).toBe(false);
  });

  it("keeps unfolded parts and scroll position across a reload", async () => {
    const comments = Array.from({ length: 8 }, (_, index) =>
      makeComment({ id: `c${index}`, html: `<p>Comment ${index}</p>` }),
    );
    const thread = makeThread({ id: "t-open", state: "open", comments });
    const row = makeRow();
    const stream = [
      {
        kind: "comment" as const,
        review: null,
        comment: makeComment({
          id: "bot-1",
          author: makeTestPerson("renovate", true),
          html: "<p>Bot text</p>",
        }),
      },
    ];
    const first = makeDetail(row, { threads: [thread], stream });
    const second = makeDetail(row, {
      threads: [thread],
      stream,
      description: "<p>Reloaded description</p>",
    });
    backendMock.getPullRequest.mockResolvedValueOnce(first).mockResolvedValueOnce(second);
    const { wrapper } = await mountPane({ row });
    await settle();
    await wrapper.get(".thread-line").trigger("click");
    await buttonWithText(wrapper, "4 more comments").trigger("click");
    await wrapper.get(".comment__head--bot").trigger("click");
    expect(wrapper.findAll(".comment").length).toBeGreaterThan(8);
    const scroll = wrapper.get(".detail__scroll").element;
    scroll.scrollTop = 140;
    backendMock.emitInbox();
    await settle();
    expect(wrapper.get(".thread-line").attributes("aria-expanded")).toBe("true");
    expect(wrapper.text()).toContain("Comment 1");
    expect(wrapper.get(".comment__head--bot").attributes("aria-expanded")).toBe("true");
    expect(wrapper.text()).toContain("Reloaded description");
    expect(scroll.scrollTop).toBe(140);
  });

  it("marks a notice ask seen after the pane has been open for a second", async () => {
    vi.useFakeTimers();
    const ask = makeTestAsk({
      key: "ready:1",
      kind: "ready",
      is_new: true,
      person: makeTestPerson("ada"),
      names: ["ada"],
      excerpt: "Looks good",
    });
    const row = makeRow({ asks: [ask], is_new: true });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row));
    const { wrapper } = await mountPane({ row });
    await vi.advanceTimersByTimeAsync(0);
    await settle();
    await vi.advanceTimersByTimeAsync(999);
    expect(backendMock.markSeen).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    await vi.advanceTimersByTimeAsync(1);
    await settle();
    expect(backendMock.markSeen).toHaveBeenCalledWith(KEY, ["ready:1"]);
    expect(wrapper.find(".notice").exists()).toBe(true);
  });

  it("only shows jump links for the parts that have content", async () => {
    const row = makeRow({ reviewers: [] });
    backendMock.getPullRequest.mockResolvedValueOnce(
      makeDetail(row, { events: [], checks: [], threads: [], stream: [] }),
    );
    const { wrapper } = await mountPane({ row });
    await settle();
    const labels = wrapper.findAll(".jump a").map((link) => link.text());
    expect(labels).toEqual(["Timeline"]);
  });

  it("opens a pull request link in PRism and other links in the browser", async () => {
    const row = makeRow();
    const description =
      '<p><a href="https://github.com/acme/web/pull/482">PR link</a> <a href="https://github.com/acme/web/issues/12">Issue link</a> <a href="https://github.com/%E0%A4%A/x/pull/1">Broken link</a></p>' +
      "<table><tr><td>wide</td></tr></table>";
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row, { description }));
    backendMock.findPullRequest.mockResolvedValue({ account_id: 2, id: "PR_482" });
    const { wrapper, router } = await mountPane({ row });
    await settle();
    expect(wrapper.find(".prism-markdown__table table").exists()).toBe(true);
    const anchors = wrapper.findAll(".prism-markdown a");
    expect(anchors).toHaveLength(3);
    await anchors[0]?.trigger("click");
    await settle();
    expect(backendMock.findPullRequest).toHaveBeenCalledWith("acme", "web", 482);
    expect(router.currentRoute.value.query.pr).toBe("2:PR_482");
    expect(backendMock.openUrl).not.toHaveBeenCalled();

    await anchors[1]?.trigger("click");
    expect(backendMock.openUrl).toHaveBeenCalledWith("https://github.com/acme/web/issues/12");

    backendMock.openUrl.mockClear();
    backendMock.findPullRequest.mockClear();
    await anchors[2]?.trigger("click");
    expect(backendMock.findPullRequest).not.toHaveBeenCalled();
    expect(backendMock.openUrl).toHaveBeenCalledWith(
      "https://github.com/%E0%A4%A/x/pull/1",
    );

    backendMock.openUrl.mockClear();
    backendMock.findPullRequest.mockClear();
    await anchors[0]?.trigger("click", { metaKey: true });
    expect(backendMock.findPullRequest).not.toHaveBeenCalled();
    expect(backendMock.openUrl).toHaveBeenCalledWith("https://github.com/acme/web/pull/482");

    backendMock.openUrl.mockClear();
    await anchors[0]?.trigger("auxclick", { button: 1 });
    expect(backendMock.openUrl).toHaveBeenCalledWith("https://github.com/acme/web/pull/482");
  });

  it("marks the last part whose top reached the bar, the first at the start and the last at the end", async () => {
    vi.useFakeTimers();
    const ask = makeTestAsk({ key: "reply:0", kind: "reply", thread: "t1", comment: "c1" });
    const row = makeRow({ asks: [ask] });
    const detail = makeDetail(row, {
      description: "<p>Description</p>",
      threads: [
        makeThread({ id: "t1", ask: "reply:0", state: "needs_you" }),
        makeThread({ id: "t2", state: "open" }),
      ],
      stream: [
        {
          kind: "comment",
          review: null,
          comment: makeComment({ id: "c1", html: "<p>Comment</p>" }),
        },
      ],
      checks: [makeCheck()],
      events: [makeEvent()],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(detail);
    const scrollSpy = expectScrollToSpy();
    const { wrapper } = await mountPane({ row });
    await vi.advanceTimersByTimeAsync(0);
    await settle();
    const scroll = wrapper.get(".detail__scroll").element as HTMLElement;
    const jump = wrapper.get(".jump").element as HTMLElement;
    const sectionBases: Record<string, number> = {
      "needs-you": 100,
      threads: 300,
      discussion: 500,
      reviewers: 700,
      checks: 900,
      timeline: 1100,
    };
    let scrollTop = 0;
    Object.defineProperty(scroll, "scrollHeight", { configurable: true, value: 1000 });
    Object.defineProperty(scroll, "clientHeight", { configurable: true, value: 200 });
    Object.defineProperty(scroll, "scrollTop", {
      configurable: true,
      get: () => scrollTop,
      set: (value: number) => {
        scrollTop = value;
      },
    });
    vi.spyOn(jump, "getBoundingClientRect").mockImplementation(() => new DOMRect(0, 0, 300, 40));
    const sections = Array.from(
      scroll.querySelectorAll<HTMLElement>("[data-jump-section]"),
    );
    for (const section of sections) {
      const base = sectionBases[section.dataset.jumpSection ?? ""] ?? 0;
      vi.spyOn(section, "getBoundingClientRect").mockImplementation(
        () => new DOMRect(0, base - scrollTop, 300, 60),
      );
    }
    const activeLabel = (): string => wrapper.get(".jump a.on").text();

    expect(activeLabel()).toContain("Needs you");
    scrollTop = 250;
    scroll.dispatchEvent(new Event("scroll"));
    await nextTick();
    expect(activeLabel()).toContain("Needs you");
    scrollTop = 300;
    scroll.dispatchEvent(new Event("scroll"));
    await nextTick();
    expect(activeLabel()).toContain("Threads");
    scrollTop = 460;
    scroll.dispatchEvent(new Event("scroll"));
    await nextTick();
    expect(activeLabel()).toContain("Discussion");
    scrollTop = 800;
    scroll.dispatchEvent(new Event("scroll"));
    await nextTick();
    expect(activeLabel()).toContain("Timeline");

    const checksLink = wrapper
      .findAll(".jump a")
      .find((link) => link.text().includes("Checks"));
    await checksLink?.trigger("click");
    expect(scrollSpy).toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(600);
    expect(activeLabel()).toContain("Checks");
    scrollTop = 800;
    scroll.dispatchEvent(new Event("scroll"));
    await nextTick();
    expect(activeLabel()).toContain("Timeline");
  });

  it("scrolls a later ask twelve pixels below the links and flashes it", async () => {
    vi.useFakeTimers();
    const first = makeTestAsk({
      key: "review_requested:0",
      kind: "review_requested",
      person: makeTestPerson("emeka"),
      is_new: false,
    });
    const second = makeTestAsk({
      key: "review_requested:1",
      kind: "review_requested",
      person: makeTestPerson("chi"),
      is_new: false,
    });
    const row = makeRow({ asks: [first, second] });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row));
    const scrollSpy = expectScrollToSpy();
    mockInitialGeometry({
      container: { top: 0, height: 500 },
      jump: 42,
      sectionTop: 300,
      cardKey: "review_requested:1",
      cardTop: 600,
      cardHeight: 100,
    });
    const { wrapper } = await mountPane({ row, ask: "review_requested:1" });
    await vi.advanceTimersByTimeAsync(0);
    await settle();
    expect(scrollSpy).toHaveBeenCalledWith(
      expect.objectContaining({ top: 600 - 42 - 12 }),
    );
    expect(wrapper.find(".notice--flash").exists()).toBe(true);
    await vi.advanceTimersByTimeAsync(1600);
    await nextTick();
    expect(wrapper.find(".notice--flash").exists()).toBe(false);
  });

  it("scrolls a first ask like its section link", async () => {
    vi.useFakeTimers();
    const ask = makeTestAsk({
      key: "review_requested:0",
      kind: "review_requested",
      person: makeTestPerson("emeka"),
      is_new: false,
    });
    const row = makeRow({ asks: [ask] });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row));
    const scrollSpy = expectScrollToSpy();
    mockInitialGeometry({
      container: { top: 0, height: 500 },
      jump: 42,
      sectionTop: 300,
      cardKey: "review_requested:0",
      cardTop: 380,
      cardHeight: 400,
    });
    const { wrapper } = await mountPane({ row, ask: "review_requested:0" });
    await vi.advanceTimersByTimeAsync(0);
    await settle();
    expect(scrollSpy).toHaveBeenCalledWith(expect.objectContaining({ top: 300 - 42 - 8 }));
    expect(wrapper.find(".notice--flash").exists()).toBe(true);
  });

  it("leaves a fully visible ask where it is and still flashes it", async () => {
    vi.useFakeTimers();
    const ask = makeTestAsk({
      key: "review_requested:0",
      kind: "review_requested",
      person: makeTestPerson("emeka"),
      is_new: false,
    });
    const row = makeRow({ asks: [ask] });
    backendMock.getPullRequest.mockResolvedValueOnce(makeDetail(row));
    const scrollSpy = expectScrollToSpy();
    mockInitialGeometry({
      container: { top: 0, height: 800 },
      jump: 42,
      sectionTop: 80,
      cardKey: "review_requested:0",
      cardTop: 140,
      cardHeight: 120,
    });
    const { wrapper } = await mountPane({ row, ask: "review_requested:0" });
    await vi.advanceTimersByTimeAsync(0);
    await settle();
    expect(scrollSpy).not.toHaveBeenCalled();
    expect(wrapper.find(".notice--flash").exists()).toBe(true);
  });

  it("marks the jump links for changes requested and failed checks, with screen reader labels", async () => {
    const ask = makeTestAsk({ key: "review_requested:0", kind: "review_requested", person: makeTestPerson("emeka") });
    const row = makeRow({
      asks: [ask],
      reviewers: [
        makeTestReviewerState("ada", "commented"),
        makeTestReviewerState("ben-okafor", "changes_requested"),
      ],
      checks: { state: "failed", total: 31, passed: 29, failed: 2, running: 0 },
    });
    const detail = makeDetail(row, {
      threads: [
        makeThread({ id: "t1", ask: "review_requested:0", state: "needs_you" }),
        makeThread({ id: "t2", state: "open" }),
      ],
      stream: [
        {
          kind: "comment",
          review: null,
          comment: makeComment({ id: "s1", html: "<p>Hello</p>" }),
        },
      ],
      checks: [makeCheck({ outcome: "failed" })],
      events: [makeEvent()],
    });
    backendMock.getPullRequest.mockResolvedValueOnce(detail);
    const { wrapper } = await mountPane({ row });
    await settle();
    const links = wrapper.findAll(".jump a");
    const find = (label: string) => links.find((link) => link.text().startsWith(label));

    const needsYou = find("Needs you");
    expect(needsYou?.attributes("aria-label")).toBe("Needs you, 1");
    expect(needsYou?.get(".n").classes()).toContain("n--you");

    const reviewers = find("Reviewers");
    expect(reviewers?.attributes("aria-label")).toBe("Reviewers, 2, changes requested");
    expect(reviewers?.findComponent(PRismCheckSign).props()).toMatchObject({
      state: "failed",
      size: 12,
    });
    expect(reviewers?.get(".n").classes()).not.toContain("n--stop");
    expect(reviewers?.get(".n").text()).toBe("2");
    if (reviewers === undefined) throw new Error("No reviewers");
    expect(tooltipOf(reviewers, ".check-sign").text).toBe("A reviewer requested changes");

    const checks = find("Checks");
    expect(checks?.attributes("aria-label")).toBe("Checks, 2 failed");
    expect(checks?.findComponent(PRismCheckSign).props()).toMatchObject({
      state: "failed",
      size: 12,
    });
    expect(checks?.get(".n").classes()).toContain("n--stop");
    expect(checks?.get(".n").text()).toBe("2");
    if (checks === undefined) throw new Error("No checks");
    expect(tooltipOf(checks, ".check-sign").text).toBe("2 of 31 checks failed");
  });

  it.each([
    [14, 8, "Checks, 8 of 14 finished", "8 of 14 checks finished"],
    [1, 0, "Checks, 0 of 1 finished", "The check is running"],
  ])("marks running checks with a ring and no number", async (total, passed, label, tip) => {
    const row = makeRow({
      reviewers: [],
      checks: { state: "running", total, passed, failed: 0, running: total - passed },
    });
    backendMock.getPullRequest.mockResolvedValueOnce(
      makeDetail(row, { checks: [makeCheck({ outcome: "running", finished_at: null })] }),
    );
    const { wrapper } = await mountPane({ row });
    await settle();
    const link = wrapper.get(".jump a");
    expect(link.attributes("aria-label")).toBe(label);
    expect(tooltipOf(link, ".check-sign").text).toBe(tip);
    expect(link.find(".n").exists()).toBe(false);
    expect(link.findComponent(PRismCheckSign).props()).toMatchObject({
      state: "running",
      done: passed,
      total,
      size: 12,
    });
  });
});
