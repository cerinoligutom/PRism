import { describe, expect, it } from "vitest";

import { isConversationKind } from "@/lib/asks";
import { imageTokenExpired } from "@/lib/imageTokens";
import { groupStreamEntries } from "@/lib/pullRequestStream";
import { buildTimeline } from "@/lib/pullRequestTimeline";
import type {
  CommentDetail,
  Event,
  Person,
  PullRequestDetail,
  ReviewState,
  Row,
  Stats,
} from "@/api/types";
import { createDemoBackend } from "./index";

const ANSWERED: Record<string, ReviewState> = {
  approved: "approved",
  changes_requested: "changes_requested",
  commented: "commented",
  dismissed: "dismissed",
};

function plainText(html: string): string {
  return html.replace(/<[^>]*>/g, " ").replace(/\s+/g, " ").trim();
}

function expectedParticipants(detail: PullRequestDetail): string[] {
  const tallies = new Map<string, { login: string; count: number }>();
  const addPerson = (person: CommentDetail["author"]): void => {
    if (person === null || person.is_bot) return;
    const key = person.login.toLowerCase();
    const current = tallies.get(key);
    if (current === undefined) tallies.set(key, { login: person.login, count: 1 });
    else current.count += 1;
  };
  for (const thread of detail.threads) {
    for (const c of thread.comments) addPerson(c.author);
  }
  for (const entry of detail.stream) {
    if (entry.kind === "comment") {
      addPerson(entry.comment.author);
    } else if (
      entry.review !== "unsubmitted" &&
      (entry.comment.html.trim() !== "" ||
        entry.review === "approved" ||
        entry.review === "changes_requested" ||
        entry.review === "dismissed")
    ) {
      addPerson(entry.comment.author);
    }
  }
  return [...tallies.values()]
    .sort((a, b) => {
      if (b.count !== a.count) return b.count - a.count;
      const login = a.login.toLowerCase().localeCompare(b.login.toLowerCase());
      return login !== 0 ? login : a.login.localeCompare(b.login);
    })
    .map((item) => item.login);
}

function expectedStats(row: Row, detail: PullRequestDetail): Stats {
  const isPerson = (person: Person | null): boolean => person === null || !person.is_bot;
  let threadComments = 0;
  let generalComments = 0;
  let reviewSummaries = 0;
  let botComments = 0;
  let reviews = 0;
  let approvals = 0;
  let changeRequests = 0;
  for (const thread of detail.threads) {
    for (const comment of thread.comments) {
      if (isPerson(comment.author)) threadComments += 1;
      else botComments += 1;
    }
  }
  for (const entry of detail.stream) {
    if (entry.kind === "comment") {
      if (isPerson(entry.comment.author)) generalComments += 1;
      else botComments += 1;
      continue;
    }
    if (entry.review === "unsubmitted") continue;
    const hasSummary = entry.comment.html.trim() !== "";
    if (isPerson(entry.comment.author)) {
      reviews += 1;
      if (entry.review === "approved") approvals += 1;
      if (entry.review === "changes_requested") changeRequests += 1;
      if (hasSummary) reviewSummaries += 1;
    } else if (hasSummary) {
      botComments += 1;
    }
  }
  const submittedReviews = detail.stream.filter(
    (entry) => entry.kind === "review" && entry.review !== "unsubmitted",
  );
  const sorted = submittedReviews
    .filter((entry) => entry.comment.author !== null)
    .filter((entry) => !entry.comment.author?.is_bot)
    .filter(
      (entry) =>
        entry.comment.author?.login.toLowerCase() !== row.author?.login.toLowerCase(),
    )
    .sort((a, b) => a.comment.at - b.comment.at);
  const firstReview = sorted[0];
  let firstReviewSeconds: number | null = null;
  if (firstReview !== undefined) {
    let start = row.opened_at;
    for (const event of detail.events) {
      if (event.kind === "marked_ready" && event.at <= firstReview.comment.at && event.at > start) {
        start = event.at;
      }
    }
    firstReviewSeconds = firstReview.comment.at - start;
  }
  let oldest: number | null = null;
  for (const thread of detail.threads) {
    if (thread.state === "resolved") continue;
    const at = thread.comments[0]?.at;
    if (at !== undefined && (oldest === null || at < oldest)) oldest = at;
  }
  const samples: number[] = [];
  for (const thread of detail.threads) {
    const first = thread.comments[0];
    if (first === undefined) continue;
    if (!isPerson(first.author)) continue;
    const firstAuthor = first.author?.login.toLowerCase() ?? null;
    const reply = thread.comments
      .slice(1)
      .find(
        (comment) =>
          isPerson(comment.author) &&
          (comment.author?.login.toLowerCase() ?? null) !== firstAuthor,
      );
    if (reply !== undefined) samples.push(reply.at - first.at);
  }
  samples.sort((a, b) => a - b);
  const responseSeconds =
    samples.length === 0 ? null : (samples[Math.floor((samples.length - 1) / 2)] ?? null);
  let latestPerson: number | null = null;
  let latestBot: number | null = null;
  const consider = (author: Person | null, at: number): void => {
    if (author !== null && author.is_bot) {
      latestBot = latestBot === null ? at : Math.max(latestBot, at);
    } else {
      latestPerson = latestPerson === null ? at : Math.max(latestPerson, at);
    }
  };
  for (const thread of detail.threads) {
    for (const comment of thread.comments) consider(comment.author, comment.at);
  }
  for (const entry of detail.stream) {
    if (entry.kind === "comment" || entry.review !== "unsubmitted") {
      consider(entry.comment.author, entry.comment.at);
    }
  }
  return {
    thread_comments: threadComments,
    general_comments: generalComments,
    review_summaries: reviewSummaries,
    bot_comments: botComments,
    participants: [],
    reviews,
    approvals,
    change_requests: changeRequests,
    threads: detail.threads.length,
    threads_resolved: detail.threads.filter((thread) => thread.state === "resolved").length,
    oldest_open_thread_at: oldest,
    response_seconds: responseSeconds,
    first_review_seconds: firstReviewSeconds,
    first_review_by: firstReview?.comment.author ?? null,
    last_comment_at: latestPerson ?? latestBot,
  };
}

function checkComment(comment: CommentDetail): string {
  expect(comment.author).not.toBeNull();
  return comment.author?.login ?? "";
}

describe("demo detail builder", () => {
  it("fits every default row's detail to its row and stats", async () => {
    const backend = createDemoBackend("default");
    const inbox = await backend.getInbox();
    for (const row of inbox.rows) {
      const detail = await backend.getPullRequest(row.key);
      expect(detail.row).toEqual(row);
      expect(detail.description.trim()).not.toBe("");
      expect(detail.events.some((event) => event.kind === "committed")).toBe(true);
      expect(detail.events.some((event) => event.kind === "review_requested")).toBe(
        row.reviewers.length > 0,
      );

      const threadCounts = { needs_you: 0, open: 0, resolved: 0 };
      for (const thread of detail.threads) threadCounts[thread.state] += 1;
      expect(threadCounts).toEqual(row.threads);

      for (const ask of detail.row.asks) {
        if (!isConversationKind(ask.kind)) continue;
        expect(ask.comment).not.toBeNull();
        if (ask.thread !== null) {
          const thread = detail.threads.find((item) => item.ask === ask.key);
          expect(thread).toBeDefined();
          expect(thread?.state).toBe("needs_you");
          expect(thread?.path).toBe(ask.path);
          expect(thread?.line).toBe(ask.line);
          const comment = thread?.comments.find((item) => item.id === ask.comment);
          expect(comment).toBeDefined();
          expect(comment?.is_new).toBe(ask.is_new);
        } else {
          const entry = detail.stream.find((item) => item.comment.id === ask.comment);
          expect(entry?.kind).toBe("comment");
          expect(entry?.comment.is_new).toBe(ask.is_new);
          if (ask.person !== null) {
            expect(entry?.comment.author?.login).toBe(ask.person.login);
          }
        }
      }

      const answered = row.reviewers.filter((reviewer) => reviewer.progress in ANSWERED);
      const reviewEntries = detail.stream.filter((entry) => entry.kind === "review");
      expect(reviewEntries).toHaveLength(answered.length);
      for (const reviewer of answered) {
        const entry = reviewEntries.find(
          (item) => item.comment.author?.login === reviewer.reviewer.name,
        );
        expect(entry?.review).toBe(ANSWERED[reviewer.progress]);
        checkComment(entry?.comment ?? {
          id: "",
          url: "",
          author: null,
          at: 0,
          html: "",
          is_new: false,
        });
      }

      expect(detail.checks).toHaveLength(row.checks.total);
      const failedOutcomes = new Set(["failed", "action_required", "cancelled"]);
      const runningOutcomes = new Set(["running", "queued"]);
      expect(
        detail.checks.filter((check) => failedOutcomes.has(check.outcome)).length,
      ).toBe(row.checks.failed);
      expect(
        detail.checks.filter((check) => runningOutcomes.has(check.outcome)).length,
      ).toBe(row.checks.running);
      expect(
        detail.checks.filter(
          (check) => !failedOutcomes.has(check.outcome) && !runningOutcomes.has(check.outcome),
        ).length,
      ).toBe(row.checks.passed);

      const events = detail.events;
      for (let index = 1; index < events.length; index += 1) {
        expect(events[index]?.at ?? 0).toBeGreaterThanOrEqual(events[index - 1]?.at ?? 0);
      }

      for (const thread of detail.threads) {
        const lines = thread.hunk.split("\n");
        const firstAdded = lines.findIndex((line) => line.startsWith("+"));
        const lastRemoved = lines.reduce(
          (last, line, index) => (line.startsWith("-") ? index : last),
          -1,
        );
        if (firstAdded >= 0 && lastRemoved >= 0) {
          expect(lastRemoved).toBeLessThan(firstAdded);
        }
      }

      const expected = expectedStats(row, detail);
      expect(detail.stats.thread_comments).toBe(expected.thread_comments);
      expect(detail.stats.general_comments).toBe(expected.general_comments);
      expect(detail.stats.review_summaries).toBe(expected.review_summaries);
      expect(detail.stats.bot_comments).toBe(expected.bot_comments);
      expect(detail.stats.reviews).toBe(expected.reviews);
      expect(detail.stats.approvals).toBe(expected.approvals);
      expect(detail.stats.change_requests).toBe(expected.change_requests);
      expect(detail.stats.threads).toBe(expected.threads);
      expect(detail.stats.threads_resolved).toBe(expected.threads_resolved);
      expect(detail.stats.oldest_open_thread_at).toBe(expected.oldest_open_thread_at);
      expect(detail.stats.response_seconds).toBe(expected.response_seconds);
      expect(detail.stats.first_review_seconds).toBe(expected.first_review_seconds);
      expect(detail.stats.first_review_by).toEqual(expected.first_review_by);
      expect(detail.stats.last_comment_at).toBe(expected.last_comment_at);
      expect(detail.stats.participants.every((person) => !person.is_bot)).toBe(true);
      expect(detail.stats.participants.map((person) => person.login)).toEqual(
        expectedParticipants(detail),
      );
    }
  });

  it("makes 482 the README pull request", async () => {
    const backend = createDemoBackend("default");
    const inbox = await backend.getInbox();
    const row = inbox.rows.find((item) => item.number === 482);
    expect(row).toBeDefined();
    if (row === undefined) return;
    expect(row.threads).toEqual({ needs_you: 3, open: 2, resolved: 7 });
    const detail = await backend.getPullRequest(row.key);
    const timeline = buildTimeline(detail);
    expect(timeline.length).toBe(10);
    expect(detail.checks).toHaveLength(12);
    expect(detail.checks.every((check) => check.outcome === "passed")).toBe(true);
    expect(new Set(detail.checks.map((check) => check.name)).size).toBe(12);
    expect(detail.checks.every((check) => !check.name.startsWith("job"))).toBe(true);
    const description = plainText(detail.description);
    const firstThreadComment = detail.threads[0]?.comments[0]?.html;
    const firstStreamComment = detail.stream[0]?.comment.html;
    expect(firstThreadComment).toBeDefined();
    expect(firstStreamComment).toBeDefined();
    if (firstThreadComment !== undefined) {
      expect(plainText(firstThreadComment)).not.toBe(description);
      expect(description).not.toContain(plainText(firstThreadComment));
    }
    if (firstStreamComment !== undefined) {
      expect(plainText(firstStreamComment)).not.toBe(description);
      expect(description).not.toContain(plainText(firstStreamComment));
    }
    const rows = groupStreamEntries(detail.stream, new Set());
    const botGroup = rows.find((item) => item.kind === "bot-group");
    expect(botGroup).toBeDefined();
    if (botGroup?.kind === "bot-group") {
      expect(botGroup.entries).toHaveLength(6);
      expect(botGroup.label).toBe("6 comments by renovate and coderabbit");
    }
    const groupIndex = rows.findIndex((item) => item.kind === "bot-group");
    expect(rows.slice(0, groupIndex).some((item) => item.kind === "entry")).toBe(true);
    expect(rows.slice(groupIndex + 1).some((item) => item.kind === "entry")).toBe(true);
    expect(
      detail.events.filter(
        (item) => item.kind === "force_pushed" && item.actor?.login === "ada",
      ),
    ).toHaveLength(12);
    expect(timeline.some((line) => line.label === "ada force-pushed 12 times")).toBe(true);
    expect(
      timeline.some((line) => line.label === "you asked ben-okafor, chi and 1 more"),
    ).toBe(true);
  });

  it("keeps 1195's ask as chi's comment and moves the long description", async () => {
    const backend = createDemoBackend("default");
    const inbox = await backend.getInbox();
    const shortRow = inbox.rows.find((item) => item.number === 1195);
    const longRow = inbox.rows.find((item) => item.number === 455);
    expect(shortRow).toBeDefined();
    expect(longRow).toBeDefined();
    if (shortRow === undefined || longRow === undefined) return;
    const shortDetail = await backend.getPullRequest(shortRow.key);
    const ask = shortDetail.row.asks.find((item) => item.kind === "comment");
    expect(ask?.person?.login).toBe("chi");
    expect(ask?.comment).not.toBeNull();
    const entry = shortDetail.stream.find((item) => item.comment.id === ask?.comment);
    expect(entry?.comment.author?.login).toBe("chi");
    expect(entry?.comment.html).toContain("Does this invalidate when a repository is tracked?");
    expect(shortDetail.description).not.toContain("contains-task-list");
    expect(shortDetail.description).not.toContain("<table");

    const longDetail = await backend.getPullRequest(longRow.key);
    const rawDoc = new DOMParser().parseFromString(longDetail.description, "text/html");
    for (const kind of ["note", "tip", "important", "warning", "caution"]) {
      expect(rawDoc.querySelector(`.markdown-alert-${kind}`)).not.toBeNull();
    }
    expect(rawDoc.querySelectorAll(".markdown-alert")).toHaveLength(5);
    expect(rawDoc.querySelector("details summary svg.octicon")).not.toBeNull();
    expect(rawDoc.querySelector("li.task-list-item br")).not.toBeNull();
    const badgeRow = Array.from(rawDoc.querySelectorAll("p")).find(
      (paragraph) => paragraph.querySelectorAll("img").length >= 3,
    );
    expect(badgeRow).toBeDefined();
    expect(rawDoc.querySelector(".js-render-enrichment-loader")).not.toBeNull();
    expect(rawDoc.querySelector(".render-plaintext-hidden pre")).not.toBeNull();
    const expired = Array.from(rawDoc.querySelectorAll("img")).find((img) =>
      (img.getAttribute("src") ?? "").includes("jwt="),
    );
    expect(expired).toBeDefined();
    expect(imageTokenExpired(expired?.getAttribute("src") ?? "", Math.floor(Date.now() / 1000))).toBe(
      true,
    );
    expect(
      longDetail.stream.some(
        (entry) =>
          entry.comment.html.includes("email-fragment") &&
          entry.comment.html.includes("email-quoted-reply") &&
          entry.comment.html.includes("email-hidden-toggle"),
      ),
    ).toBe(true);
    expect(longDetail.description).toContain("contains-task-list");
    expect(longDetail.description).toContain("<table");
    expect(longDetail.description).toContain("<img");
    expect(longDetail.description).toContain("<details");
    expect(longDetail.row.asks.every((item) => !isConversationKind(item.kind))).toBe(true);
    expect(longDetail.row.asks.map((item) => item.kind)).toEqual(["conflicts"]);
  });

  it("ends merged, closed and queued demo timelines with their phase after the commits", async () => {
    const backend = createDemoBackend("default");
    const inbox = await backend.getInbox();
    const archive = await backend.getArchive();
    const cases: Array<[Row | undefined, Event["kind"]]> = [
      [inbox.rows.find((row) => row.number === 1190), "queued"],
      [archive.find((row) => row.number === 450), "merged"],
      [archive.find((row) => row.number === 1150), "closed"],
    ];
    for (const [row, kind] of cases) {
      expect(row).toBeDefined();
      if (row === undefined) continue;
      const detail = await backend.getPullRequest(row.key);
      const event = detail.events.find((item) => item.kind === kind);
      expect(event).toMatchObject({ at: row.status_since, actor: row.author });
      const lastCommit = detail.events.filter((item) => item.kind === "committed").at(-1);
      expect(lastCommit).toBeDefined();
      expect(lastCommit?.at ?? 0).toBeLessThanOrEqual(event?.at ?? 0);
    }
  });
});
