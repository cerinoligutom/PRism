import type {
  Ask,
  CheckRun,
  CommentDetail,
  Event,
  Person,
  PullRequestDetail,
  ReviewState,
  Reviewer,
  ReviewerProgress,
  ReviewerState,
  Row,
  Stats,
  StreamEntry,
  ThreadDetail,
} from "../types";
import { isConversationKind } from "@/lib/asks";
import { PEOPLE } from "./people";
import { HOUR, MINUTE } from "./rowBuilder";

export type DetailParts = Pick<
  PullRequestDetail,
  "description" | "threads" | "stream" | "checks" | "events" | "stats"
>;

const PEOPLE_POOL: readonly Person[] = [
  PEOPLE.ada,
  PEOPLE.ben,
  PEOPLE.chi,
  PEOPLE.dana,
  PEOPLE.emeka,
  PEOPLE.farah,
];

const FAILED_CHECK_NAMES = ["lint", "test (ubuntu)", "integration (postgres)"];
const RUNNING_CHECK_NAMES = ["build", "e2e", "test (windows)"];
const PASSED_CHECK_NAMES = [
  "test (macos)",
  "test (ubuntu)",
  "test (windows)",
  "lint",
  "typecheck",
  "clippy",
  "rustfmt",
  "build",
  "docs",
  "e2e",
  "integration (postgres)",
  "integration (redis)",
];

export function slug(text: string): string {
  return text.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "item";
}

function personAt(index: number): Person {
  const length = PEOPLE_POOL.length;
  const slot = ((index % length) + length) % length;
  return PEOPLE_POOL[slot] ?? PEOPLE.ada;
}

function escapeHtml(text: string): string {
  return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

/** GitHub-style paragraph with mentions marked up. */
export function paragraph(text: string): string {
  const escaped = escapeHtml(text);
  const withMentions = escaped.replace(
    /(^|[^\w])@([a-z0-9-]+)/gi,
    '$1<span class="mention">@$2</span>',
  );
  return `<p>${withMentions}</p>`;
}

export function makeComment(
  id: string,
  row: Row,
  author: Person | null,
  at: number,
  html: string,
  isNew = false,
): CommentDetail {
  return { id, url: `${row.url}#${id}`, author, at, html, is_new: isNew };
}

export function makeCheck(
  row: Row,
  name: string,
  workflow: string | null,
  outcome: CheckRun["outcome"],
  startedAt: number,
  finishedAt: number | null,
): CheckRun {
  return {
    name,
    workflow,
    outcome,
    started_at: startedAt,
    finished_at: finishedAt,
    url: `${row.url}/checks`,
  };
}

export function streamComment(comment: CommentDetail): StreamEntry {
  return { kind: "comment", review: null, comment };
}

export function genericHunk(index: number): string {
  return [
    `     const value = load(${index});`,
    "-    const previous = value;",
    "+    const next = value;",
    "+    save(next);",
  ].join("\n");
}

export function askCommentId(ask: Ask): string {
  if (ask.comment !== null && ask.comment.trim() !== "") return ask.comment;
  return `comment-${slug(ask.key)}`;
}

/** Copies the row and gives every conversation ask the id of its comment. */
export function prepareRow(row: Row): Row {
  const copy = structuredClone(row);
  for (const ask of copy.asks) {
    if (!isConversationKind(ask.kind)) continue;
    if (ask.comment === null || ask.comment.trim() === "") {
      ask.comment = askCommentId(ask);
    }
  }
  return copy;
}

function uniqueId(base: string, used: Set<string>): string {
  if (!used.has(base)) {
    used.add(base);
    return base;
  }
  let suffix = 2;
  while (used.has(`${base}-${suffix}`)) suffix += 1;
  const id = `${base}-${suffix}`;
  used.add(id);
  return id;
}

function lastCommentAt(thread: ThreadDetail): number {
  return thread.comments[thread.comments.length - 1]?.at ?? 0;
}

function askThread(ask: Ask, row: Row, index: number, used: Set<string>): ThreadDetail {
  const id = uniqueId(ask.thread ?? `thread-${index + 1}`, used);
  const commentId = ask.comment ?? askCommentId(ask);
  const author = ask.person ?? PEOPLE.ben;
  const excerpt = ask.excerpt?.trim() ?? "";
  const html = excerpt === "" ? "<p>Added a note on this line.</p>" : paragraph(excerpt);
  return {
    id,
    url: `${row.url}#discussion_r${index + 1}`,
    path: ask.path ?? `src/${row.repo}/change-${index + 1}.ts`,
    line: ask.line,
    state: "needs_you",
    is_outdated: index === 1,
    resolved_by: null,
    ask: ask.key,
    hunk: genericHunk(index),
    comments: [makeComment(commentId, row, author, ask.at, html, ask.is_new)],
  };
}

function extraThread(
  state: "needs_you" | "open" | "resolved",
  index: number,
  row: Row,
  used: Set<string>,
): ThreadDetail {
  const prefix = state === "needs_you" ? "needs" : state;
  const id = uniqueId(`thread-${prefix}-${index + 1}`, used);
  const firstAt = Math.max(row.opened_at, row.updated_at - (index + 1) * HOUR);
  const firstAuthor = personAt(row.number + index * 3 + (state === "resolved" ? 1 : 0));
  const note =
    state === "resolved"
      ? "Should this use the shared helper?"
      : "Could this branch be simpler?";
  const comments = [
    makeComment(`comment-${id}-1`, row, firstAuthor, firstAt, paragraph(note)),
  ];
  if (state === "resolved") {
    const replyAuthor = row.author ?? PEOPLE.you;
    const replyAt = Math.min(row.updated_at, firstAt + ((index % 3) + 1) * HOUR);
    comments.push(
      makeComment(`comment-${id}-2`, row, replyAuthor, replyAt, paragraph("Yes, updated now.")),
    );
  }
  return {
    id,
    url: `${row.url}#discussion_${id}`,
    path: `src/${row.repo}/module-${index + 1}.ts`,
    line: 12 + index * 7,
    state,
    is_outdated: index === 1,
    resolved_by: state === "resolved" ? (row.author ?? PEOPLE.you) : null,
    ask: null,
    hunk: genericHunk(index + 1),
    comments,
  };
}

function buildThreads(row: Row): ThreadDetail[] {
  const used = new Set<string>();
  const needsYou = row.asks
    .map((ask, index) => ({ ask, index }))
    .filter(({ ask }) => isConversationKind(ask.kind) && ask.thread !== null)
    .map(({ ask, index }) => askThread(ask, row, index, used))
    .sort((a, b) => lastCommentAt(b) - lastCommentAt(a));
  const extraNeeds = Math.max(0, row.threads.needs_you - needsYou.length);
  for (let index = 0; index < extraNeeds; index += 1) {
    needsYou.push(extraThread("needs_you", index, row, used));
  }
  const open: ThreadDetail[] = [];
  for (let index = 0; index < row.threads.open; index += 1) {
    open.push(extraThread("open", index, row, used));
  }
  open.sort((a, b) => (a.comments[0]?.at ?? 0) - (b.comments[0]?.at ?? 0));
  const resolved: ThreadDetail[] = [];
  for (let index = 0; index < row.threads.resolved; index += 1) {
    resolved.push(extraThread("resolved", index, row, used));
  }
  resolved.sort((a, b) => lastCommentAt(b) - lastCommentAt(a));
  return [...needsYou, ...open, ...resolved];
}

function buildAskStream(row: Row, asks: readonly Ask[]): StreamEntry[] {
  const stream: StreamEntry[] = [];
  asks.forEach((ask) => {
    if (!isConversationKind(ask.kind) || ask.thread !== null) return;
    const id = ask.comment ?? askCommentId(ask);
    const author = ask.person ?? row.author ?? PEOPLE.you;
    const excerpt = ask.excerpt?.trim() ?? "";
    const html =
      excerpt === "" ? "<p>Commented on the pull request.</p>" : paragraph(excerpt);
    stream.push(streamComment(makeComment(id, row, author, ask.at, html, ask.is_new)));
  });
  return stream;
}

function reviewStateFor(progress: ReviewerProgress): ReviewState | null {
  switch (progress) {
    case "pending":
      return null;
    case "approved":
      return "approved";
    case "changes_requested":
      return "changes_requested";
    case "commented":
      return "commented";
    case "dismissed":
      return "dismissed";
  }
}

function personForReviewer(reviewer: Reviewer): Person {
  return {
    login: reviewer.name.trim() === "" ? "unknown" : reviewer.name,
    avatar_url: reviewer.avatar_url,
    is_bot: reviewer.kind === "bot",
  };
}

function reviewHtml(state: ReviewerState, row: Row): string {
  const ask = row.asks.find(
    (item) =>
      item.kind === "changes_requested" &&
      item.person !== null &&
      item.person.login.toLowerCase() === state.reviewer.name.toLowerCase(),
  );
  if (ask?.excerpt !== null && ask?.excerpt !== undefined && ask.excerpt.trim() !== "") {
    return paragraph(ask.excerpt);
  }
  switch (state.progress) {
    case "approved":
      return "<p>Looks good to me.</p>";
    case "changes_requested":
      return "<p>Please make the requested changes.</p>";
    case "dismissed":
      return "<p>This review was dismissed.</p>";
    default:
      return "<p>Left a few comments.</p>";
  }
}

function buildReviews(row: Row): StreamEntry[] {
  const stream: StreamEntry[] = [];
  row.reviewers.forEach((state, index) => {
    const review = reviewStateFor(state.progress);
    if (review === null) return;
    const author = personForReviewer(state.reviewer);
    const matching = row.asks.find(
      (ask) =>
        ask.kind === "changes_requested" &&
        ask.person !== null &&
        ask.person.login.toLowerCase() === author.login.toLowerCase(),
    );
    stream.push({
      kind: "review",
      review,
      comment: makeComment(
        `review-${index + 1}-${slug(author.login)}`,
        row,
        author,
        state.at ?? row.updated_at,
        reviewHtml(state, row),
        matching?.is_new ?? false,
      ),
    });
  });
  return stream;
}

function buildChecks(row: Row, now: number): CheckRun[] {
  const failedAsk = row.asks.find((ask) => ask.kind === "checks_failed");
  const failedNames = failedAsk?.names ?? [];
  const checks: CheckRun[] = [];
  let position = 0;
  const add = (
    count: number,
    outcome: CheckRun["outcome"],
    names: readonly string[],
    fallback: readonly string[],
  ): void => {
    for (let index = 0; index < count; index += 1) {
      const base = names[index] ?? fallback[index % fallback.length] ?? "check";
      const name = index < names.length ? base : `${base} (${Math.floor(index / fallback.length) + 1})`;
      const started = now - (90 - position) * MINUTE;
      const finished =
        outcome === "running" || outcome === "queued"
          ? null
          : started + ((position % 4) + 1) * MINUTE;
      checks.push(makeCheck(row, name, "CI", outcome, started, finished));
      position += 1;
    }
  };
  add(row.checks.failed, "failed", failedNames, FAILED_CHECK_NAMES);
  add(row.checks.running, "running", [], RUNNING_CHECK_NAMES);
  add(row.checks.passed, "passed", [], PASSED_CHECK_NAMES);
  const leftover = Math.max(0, row.checks.total - checks.length);
  for (let index = 0; index < leftover; index += 1) {
    const started = now - 45 * MINUTE;
    checks.push(
      makeCheck(
        row,
        `job ${position + index + 1}`,
        "CI",
        "skipped",
        started,
        started + MINUTE,
      ),
    );
  }
  return checks;
}

function statusEvent(row: Row): Event | null {
  const statusKind: Event["kind"] | null =
    row.state === "merged" || row.state === "closed"
      ? row.state
      : row.queue !== null
        ? "queued"
        : null;
  if (statusKind === null) return null;
  return {
    kind: statusKind,
    at: row.status_since,
    actor: row.author ?? PEOPLE.you,
    reviewer: null,
    text: null,
  };
}

function buildEvents(row: Row): Event[] {
  const actor = row.author ?? PEOPLE.you;
  const events: Event[] = [];
  row.reviewers.forEach((reviewer, index) => {
    events.push({
      kind: "review_requested",
      at: row.opened_at + index * MINUTE,
      actor,
      reviewer: reviewer.reviewer,
      text: null,
    });
  });
  const status = statusEvent(row);
  // Commits stop at the phase event so none lands after it.
  const end = status === null ? row.updated_at : Math.min(row.updated_at, status.at);
  const span = Math.max(0, end - row.opened_at);
  const texts = [
    "Start on the change",
    "Add tests for the change",
    "Address review notes",
  ];
  [0.35, 0.6, 0.85].forEach((fraction, index) => {
    const at = row.opened_at + Math.floor(span * fraction);
    events.push({
      kind: "committed",
      at: status === null ? at : Math.min(at, status.at),
      actor,
      reviewer: null,
      text: texts[index] ?? "Update the change",
    });
  });
  if (status !== null) events.push(status);
  events.sort((a, b) => a.at - b.at);
  return events;
}

function defaultDescription(row: Row): string {
  const title = row.title.trim();
  const sentence = title.endsWith(".") ? title : `${title}.`;
  return `<p>${escapeHtml(sentence)}</p><p>Updates the implementation and its tests.</p>`;
}

export function buildBaseDetail(row: Row, now: number, done: readonly Ask[]): DetailParts {
  const stream = [...buildAskStream(row, [...row.asks, ...done]), ...buildReviews(row)];
  stream.sort((a, b) => a.comment.at - b.comment.at);
  return {
    description: defaultDescription(row),
    threads: buildThreads(row),
    stream,
    checks: buildChecks(row, now),
    events: buildEvents(row),
    stats: emptyStats(),
  };
}

function emptyStats(): Stats {
  return {
    thread_comments: 0,
    general_comments: 0,
    review_summaries: 0,
    bot_comments: 0,
    participants: [],
    reviews: 0,
    approvals: 0,
    change_requests: 0,
    threads: 0,
    threads_resolved: 0,
    oldest_open_thread_at: null,
    response_seconds: null,
    first_review_seconds: null,
    first_review_by: null,
    last_comment_at: null,
  };
}

function addParticipant(
  tallies: Map<string, { person: Person; count: number }>,
  person: Person | null,
): void {
  if (person === null || person.is_bot) return;
  const key = person.login.toLowerCase();
  const existing = tallies.get(key);
  if (existing !== undefined) existing.count += 1;
  else tallies.set(key, { person, count: 1 });
}

function participantsFor(parts: DetailParts): Person[] {
  const tallies = new Map<string, { person: Person; count: number }>();
  for (const thread of parts.threads) {
    for (const comment of thread.comments) addParticipant(tallies, comment.author);
  }
  for (const entry of parts.stream) {
    if (entry.kind === "comment") {
      addParticipant(tallies, entry.comment.author);
      continue;
    }
    if (entry.review === "unsubmitted") continue;
    const counts =
      entry.comment.html.trim() !== "" ||
      entry.review === "approved" ||
      entry.review === "changes_requested" ||
      entry.review === "dismissed";
    if (counts) addParticipant(tallies, entry.comment.author);
  }
  return [...tallies.values()]
    .sort((a, b) => {
      if (b.count !== a.count) return b.count - a.count;
      const login = a.person.login.toLowerCase().localeCompare(b.person.login.toLowerCase());
      if (login !== 0) return login;
      return a.person.login.localeCompare(b.person.login);
    })
    .map((tally) => tally.person);
}

function authorLogin(person: Person | null): string | null {
  return person === null ? null : person.login.toLowerCase();
}

function isPersonAuthor(person: Person | null): boolean {
  return person === null || !person.is_bot;
}

function responseSeconds(parts: DetailParts): number | null {
  const samples: number[] = [];
  for (const thread of parts.threads) {
    const first = thread.comments[0];
    if (first === undefined) continue;
    if (!isPersonAuthor(first.author)) continue;
    const firstAuthor = authorLogin(first.author);
    const reply = thread.comments
      .slice(1)
      .find(
        (comment) =>
          isPersonAuthor(comment.author) && authorLogin(comment.author) !== firstAuthor,
      );
    if (reply !== undefined) samples.push(reply.at - first.at);
  }
  if (samples.length === 0) return null;
  samples.sort((a, b) => a - b);
  return samples[Math.floor((samples.length - 1) / 2)] ?? null;
}

function firstReview(row: Row, parts: DetailParts): CommentDetail | null {
  const author = row.author?.login.toLowerCase() ?? null;
  const reviews = parts.stream
    .filter(
      (entry) =>
        entry.kind === "review" &&
        entry.review !== null &&
        entry.review !== "unsubmitted" &&
        entry.comment.author !== null &&
        !entry.comment.author.is_bot &&
        entry.comment.author.login.toLowerCase() !== author,
    )
    .sort((a, b) => a.comment.at - b.comment.at);
  return reviews[0]?.comment ?? null;
}

function readyAt(row: Row, parts: DetailParts, at: number): number {
  let start = row.opened_at;
  for (const event of parts.events) {
    if (event.kind === "marked_ready" && event.at <= at && event.at > start) start = event.at;
  }
  return start;
}

interface CommentTotals {
  readonly threadComments: number;
  readonly generalComments: number;
  readonly reviewSummaries: number;
  readonly botComments: number;
  readonly reviews: number;
  readonly approvals: number;
  readonly changeRequests: number;
}

function commentTotals(parts: DetailParts): CommentTotals {
  let threadComments = 0;
  let generalComments = 0;
  let reviewSummaries = 0;
  let botComments = 0;
  let reviews = 0;
  let approvals = 0;
  let changeRequests = 0;
  for (const thread of parts.threads) {
    for (const comment of thread.comments) {
      if (isPersonAuthor(comment.author)) threadComments += 1;
      else botComments += 1;
    }
  }
  for (const entry of parts.stream) {
    if (entry.kind === "comment") {
      if (isPersonAuthor(entry.comment.author)) generalComments += 1;
      else botComments += 1;
      continue;
    }
    if (entry.review === "unsubmitted") continue;
    const hasSummary = entry.comment.html.trim() !== "";
    if (isPersonAuthor(entry.comment.author)) {
      reviews += 1;
      if (entry.review === "approved") approvals += 1;
      if (entry.review === "changes_requested") changeRequests += 1;
      if (hasSummary) reviewSummaries += 1;
    } else if (hasSummary) {
      botComments += 1;
    }
  }
  return {
    threadComments,
    generalComments,
    reviewSummaries,
    botComments,
    reviews,
    approvals,
    changeRequests,
  };
}

function lastCommentTime(parts: DetailParts): number | null {
  let person: number | null = null;
  let bot: number | null = null;
  const consider = (author: Person | null, at: number): void => {
    if (author !== null && author.is_bot) {
      bot = bot === null ? at : Math.max(bot, at);
    } else {
      person = person === null ? at : Math.max(person, at);
    }
  };
  for (const thread of parts.threads) {
    for (const comment of thread.comments) consider(comment.author, comment.at);
  }
  for (const entry of parts.stream) {
    if (entry.kind === "comment" || entry.review !== "unsubmitted") {
      consider(entry.comment.author, entry.comment.at);
    }
  }
  return person ?? bot;
}

function oldestOpenThread(parts: DetailParts): number | null {
  let oldest: number | null = null;
  for (const thread of parts.threads) {
    if (thread.state === "resolved") continue;
    const at = thread.comments[0]?.at;
    if (at === undefined) continue;
    if (oldest === null || at < oldest) oldest = at;
  }
  return oldest;
}

export function computeStats(row: Row, parts: DetailParts): Stats {
  const totals = commentTotals(parts);
  const first = firstReview(row, parts);
  return {
    thread_comments: totals.threadComments,
    general_comments: totals.generalComments,
    review_summaries: totals.reviewSummaries,
    bot_comments: totals.botComments,
    participants: participantsFor(parts),
    reviews: totals.reviews,
    approvals: totals.approvals,
    change_requests: totals.changeRequests,
    threads: parts.threads.length,
    threads_resolved: parts.threads.filter((thread) => thread.state === "resolved").length,
    oldest_open_thread_at: oldestOpenThread(parts),
    response_seconds: responseSeconds(parts),
    first_review_seconds: first === null ? null : first.at - readyAt(row, parts, first.at),
    first_review_by: first?.author ?? null,
    last_comment_at: lastCommentTime(parts),
  };
}
