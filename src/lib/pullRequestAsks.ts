import type {
  Ask,
  AskKind,
  CheckOutcome,
  CheckRun,
  CommentDetail,
  PullRequestDetail,
  ReviewState,
  StreamEntry,
  ThreadDetail,
} from "@/api/types";
import { formatDuration } from "./pullRequestStats";
import { formatRelativeAgo, formatShortTime } from "./format";
import { excerptFromHtml } from "./htmlText";

const CONVERSATION_KINDS: ReadonlySet<AskKind> = new Set([
  "mention",
  "reply",
  "thread",
  "comment",
  "follow_up",
]);

export function isConversationAsk(ask: Ask): boolean {
  return CONVERSATION_KINDS.has(ask.kind);
}

export type AskActionKind = "github" | "checks" | "discussion";

export interface AskAction {
  readonly label: string;
  readonly kind: AskActionKind;
}

export function askAction(ask: Ask): AskAction {
  switch (ask.kind) {
    case "review_requested":
    case "review_again":
    case "team_review":
      return { label: "Review on GitHub", kind: "github" };
    case "unsubmitted_review":
      return { label: "Finish it on GitHub", kind: "github" };
    case "checks_failed":
      return { label: "See the checks", kind: "checks" };
    case "ready":
      return { label: "Merge on GitHub", kind: "github" };
    default:
      return { label: "Open on GitHub", kind: "github" };
  }
}

/** What happened, for the right side of a conversation card's head. */
export function askEventText(ask: Ask, now: number): string {
  const verb =
    ask.kind === "reply" ? "Replied" : ask.kind === "mention" ? "Mentioned you" : "Commented";
  return `${verb} ${formatRelativeAgo(ask.at, now)}`;
}

export function reviewLabel(review: ReviewState): string {
  switch (review) {
    case "approved":
      return "approved";
    case "changes_requested":
      return "requested changes";
    case "commented":
      return "commented";
    case "dismissed":
      return "dismissed";
    case "unsubmitted":
      return "started a review";
  }
}

export function reviewTone(review: ReviewState): "approved" | "changes" | "open" | "draft" {
  switch (review) {
    case "approved":
      return "approved";
    case "changes_requested":
      return "changes";
    case "commented":
      return "open";
    case "dismissed":
    case "unsubmitted":
      return "draft";
  }
}

export interface CommentSplit {
  readonly head: readonly CommentDetail[];
  readonly middle: readonly CommentDetail[];
  readonly tail: readonly CommentDetail[];
  readonly hiddenCount: number;
}

/** First comment, the folded middle, and the last three. */
export function splitThreadComments(comments: readonly CommentDetail[]): CommentSplit {
  if (comments.length <= 5) {
    return { head: comments, middle: [], tail: [], hiddenCount: 0 };
  }
  return {
    head: comments.slice(0, 1),
    middle: comments.slice(1, -3),
    tail: comments.slice(-3),
    hiddenCount: comments.length - 4,
  };
}

export interface ThreadLineInfo {
  readonly pathLine: string;
  readonly excerpt: string;
  readonly author: CommentDetail["author"];
  readonly commentCount: number;
  readonly time: string;
}

export function threadLineInfo(thread: ThreadDetail, now: number): ThreadLineInfo {
  const last = thread.comments[thread.comments.length - 1] ?? null;
  const pathLine = thread.line === null ? thread.path : `${thread.path}:${thread.line}`;
  return {
    pathLine,
    excerpt: last === null ? "" : excerptFromHtml(last.html, 160),
    author: last?.author ?? null,
    commentCount: thread.comments.length,
    time: last === null ? "" : formatShortTime(last.at, now),
  };
}

export function threadStateText(thread: ThreadDetail): string {
  if (thread.state === "needs_you") return "Needs you";
  if (thread.state === "resolved") {
    return thread.resolved_by === null ? "Resolved" : `Resolved by ${thread.resolved_by.login}`;
  }
  return "Open";
}

export interface ThreadGroups {
  readonly open: readonly ThreadDetail[];
  readonly resolved: readonly ThreadDetail[];
}

export function groupThreads(threads: readonly ThreadDetail[]): ThreadGroups {
  return {
    open: threads.filter((thread) => thread.state === "open"),
    resolved: threads.filter((thread) => thread.state === "resolved"),
  };
}

export type CheckGroup = "failed" | "running" | "passed";

export interface CheckView {
  readonly check: CheckRun;
  readonly label: string;
  readonly duration: string | null;
  readonly group: CheckGroup;
}

export interface CheckGroups {
  readonly failed: readonly CheckView[];
  readonly running: readonly CheckView[];
  readonly passed: readonly CheckView[];
}

function outcomeGroup(outcome: CheckOutcome): CheckGroup {
  switch (outcome) {
    case "failed":
    case "action_required":
    case "cancelled":
      return "failed";
    case "running":
    case "queued":
      return "running";
    default:
      return "passed";
  }
}

export function checkLabel(check: CheckRun): string {
  const workflow = check.workflow?.trim() ?? "";
  return workflow.length > 0 ? `${workflow} / ${check.name}` : check.name;
}

export function checkDuration(check: CheckRun, now: number): string | null {
  if (check.started_at === null) return null;
  const end = check.finished_at ?? now;
  return formatDuration(Math.max(0, end - check.started_at));
}

export function groupChecks(checks: readonly CheckRun[], now: number): CheckGroups {
  const failed: CheckView[] = [];
  const running: CheckView[] = [];
  const passed: CheckView[] = [];
  for (const check of checks) {
    const group = outcomeGroup(check.outcome);
    const view: CheckView = {
      check,
      label: checkLabel(check),
      duration: checkDuration(check, now),
      group,
    };
    if (group === "failed") failed.push(view);
    else if (group === "running") running.push(view);
    else passed.push(view);
  }
  return { failed, running, passed };
}

/** The comment a conversation ask points at, if it is in the stream. */
export function streamEntryForComment(
  stream: readonly StreamEntry[],
  commentId: string | null,
): StreamEntry | null {
  if (commentId === null) return null;
  return stream.find((entry) => entry.comment.id === commentId) ?? null;
}

/** The whole review text behind a requested-changes ask, when the stream has it. */
export function requestedChangesText(
  stream: readonly StreamEntry[],
  ask: Ask,
): CommentDetail | null {
  if (ask.kind !== "changes_requested") return null;
  const reviews = stream.filter(
    (entry) => entry.kind === "review" && entry.review === "changes_requested",
  );
  if (reviews.length === 0) return null;
  const login = ask.person?.login ?? null;
  let chosen: StreamEntry | null = null;
  for (const entry of reviews) {
    const author = entry.comment.author?.login ?? null;
    if (login !== null && author === login) {
      if (chosen === null || entry.comment.at >= chosen.comment.at) chosen = entry;
    }
  }
  if (chosen === null) {
    for (const entry of reviews) {
      if (chosen === null || entry.comment.at >= chosen.comment.at) chosen = entry;
    }
  }
  if (chosen === null || chosen.comment.html.trim() === "") return null;
  return chosen.comment;
}

export interface DoneAskEntry {
  readonly index: number;
  readonly ask: Ask;
}

export interface AskItemBase {
  readonly key: string;
  readonly askKey: string;
}

export type AskItem =
  | (AskItemBase & { readonly kind: "thread"; readonly ask: Ask; readonly thread: ThreadDetail })
  | (AskItemBase & { readonly kind: "discussion"; readonly ask: Ask })
  | (AskItemBase & { readonly kind: "notice"; readonly ask: Ask })
  | (AskItemBase & { readonly kind: "done" });

function askItemFor(
  ask: Ask,
  detail: PullRequestDetail,
  doneEntries: ReadonlyMap<string, DoneAskEntry>,
): AskItem {
  if (doneEntries.has(ask.key)) {
    return { kind: "done", key: `done-${ask.key}`, askKey: ask.key };
  }
  if (isConversationAsk(ask)) {
    if (ask.thread === null) {
      return { kind: "discussion", key: `ask-${ask.key}`, askKey: ask.key, ask };
    }
    const thread =
      detail.threads.find((item) => item.ask === ask.key) ??
      detail.threads.find((item) => item.id === ask.thread);
    if (thread !== undefined) {
      return { kind: "thread", key: `ask-${ask.key}`, askKey: ask.key, ask, thread };
    }
  }
  return { kind: "notice", key: `ask-${ask.key}`, askKey: ask.key, ask };
}

/** One item per ask, with folded Done lines kept where their asks were. */
export function askItemsForDetail(
  detail: PullRequestDetail | null,
  asks: readonly Ask[],
  doneEntries: ReadonlyMap<string, DoneAskEntry>,
): readonly AskItem[] {
  if (detail === null) return [];
  const items: AskItem[] = asks.map((ask) => askItemFor(ask, detail, doneEntries));
  const gone = [...doneEntries.entries()]
    .filter(([askKey]) => !asks.some((ask) => ask.key === askKey))
    .sort((a, b) => a[1].index - b[1].index);
  for (const [askKey, entry] of gone) {
    const item: AskItem = { kind: "done", key: `done-${askKey}`, askKey };
    items.splice(Math.min(entry.index, items.length), 0, item);
  }
  return items;
}
