import type { Ask, AskKind, Person } from "@/api/types";
import { formatShortTime, nowSeconds } from "./format";
import { DELETED_ACCOUNT } from "./names";
import type { Tone } from "./tones";

export type AskIcon =
  | "at-sign"
  | "reply"
  | "message-square"
  | "eye"
  | "pencil"
  | "users"
  | "hand"
  | "circle-x"
  | "triangle-alert"
  | "arrow-down-to-line"
  | "lock"
  | "circle-check";

export type SegmentKind = "text" | "strong" | "code" | "quote";

export interface AskSegment {
  readonly kind: SegmentKind;
  readonly text: string;
  /** Full path, when the text is the short file name and line. */
  readonly title?: string;
}

export interface AskContext {
  readonly baseBranch?: string | null;
  readonly now?: number;
}

export interface AskLine {
  readonly person: Person | null;
  readonly segments: readonly AskSegment[];
  /** The same line as one plain sentence, for screen readers and titles. */
  readonly label: string;
  /** Stands before the time, for example "3 comments". */
  readonly countLabel: string | null;
  readonly time: string;
  readonly at: number;
}

const CONVERSATION_KINDS: ReadonlySet<AskKind> = new Set([
  "mention",
  "reply",
  "thread",
  "comment",
  "follow_up",
]);

/** Whoever wrote a conversation and has deleted the account since. */
const GONE: Person = { login: DELETED_ACCOUNT, avatar_url: null, is_bot: false };

/** Whether an ask is about a conversation, which can be marked as done. */
export function isConversationKind(kind: AskKind): boolean {
  return CONVERSATION_KINDS.has(kind);
}

export const ASK_ICONS: Record<AskKind, AskIcon> = {
  mention: "at-sign",
  reply: "reply",
  thread: "message-square",
  comment: "message-square",
  follow_up: "message-square",
  review_requested: "eye",
  review_again: "eye",
  unsubmitted_review: "pencil",
  team_review: "users",
  changes_requested: "hand",
  checks_failed: "circle-x",
  conflicts: "triangle-alert",
  behind: "arrow-down-to-line",
  blocked: "lock",
  ready: "circle-check",
};

/** What it's about: a conversation, a review, or your own pull request. */
export const ASK_TONE: Record<AskKind, Tone> = {
  mention: "talk",
  reply: "talk",
  thread: "talk",
  comment: "talk",
  follow_up: "talk",
  review_requested: "review",
  review_again: "review",
  unsubmitted_review: "review",
  team_review: "review",
  changes_requested: "stop",
  checks_failed: "stop",
  conflicts: "stop",
  behind: "stop",
  blocked: "stop",
  ready: "go",
};

export const text = (value: string): AskSegment => ({ kind: "text", text: value });
export const strong = (value: string): AskSegment => ({ kind: "strong", text: value });
const quote = (value: string): AskSegment => ({ kind: "quote", text: value });
const code = (value: string, title?: string): AskSegment =>
  title === undefined ? { kind: "code", text: value } : { kind: "code", text: value, title };

/** Join segments into one sentence with single spaces between them. */
export function segmentsText(segments: readonly AskSegment[]): string {
  return segments.map((segment) => segment.text).join(" ");
}

/** Join names the way prose does: `ada`, `ada and ben`, `ada, ben and chi`. */
export function joinNames(names: readonly string[]): string {
  const clean = names.filter((name) => name.length > 0);
  if (clean.length === 0) return "";
  if (clean.length === 1) return clean[0] ?? "";
  if (clean.length === 2) return `${clean[0]} and ${clean[1]}`;
  return `${clean.slice(0, -1).join(", ")} and ${clean[clean.length - 1]}`;
}

function segmentLabel(segments: readonly AskSegment[]): string {
  return segments
    .map((segment) => (segment.kind === "quote" ? `"${segment.text}"` : segment.text))
    .join(" ")
    .replace(/ ,/g, ",");
}

function placeSegments(ask: Ask, preposition: string): AskSegment[] {
  if (ask.path === null || ask.path === "") return [];
  const name = ask.path.split("/").pop() ?? ask.path;
  const short = ask.line === null ? name : `${name}:${ask.line}`;
  const full = ask.line === null ? ask.path : `${ask.path}:${ask.line}`;
  return [text(preposition), code(short, full)];
}

function excerptSegments(ask: Ask): AskSegment[] {
  if (ask.excerpt === null || ask.excerpt === "") return [];
  return [quote(ask.excerpt)];
}

function actorName(ask: Ask): string {
  if (ask.person !== null) return ask.person.login;
  return CONVERSATION_KINDS.has(ask.kind) ? DELETED_ACCOUNT : "";
}

function conversationSegments(ask: Ask): AskSegment[] {
  const segments: AskSegment[] = [strong(actorName(ask))];
  switch (ask.kind) {
    case "mention":
      segments.push(text("mentioned you"));
      if (ask.thread === null) {
        if (ask.comment === null) segments.push(text("in the description"));
      } else {
        segments.push(...placeSegments(ask, "in"));
      }
      break;
    case "reply":
      segments.push(text("replied"));
      segments.push(...placeSegments(ask, "in"));
      break;
    case "thread":
      if (ask.path !== null && ask.path !== "") {
        segments.push(text("commented on"));
        segments.push(...placeSegments(ask, "on").slice(1));
      } else {
        segments.push(text("commented"));
      }
      break;
    case "comment":
    case "follow_up":
      segments.push(text("commented"));
      break;
    default:
      break;
  }
  segments.push(...excerptSegments(ask));
  return segments;
}

function reviewAgainQuote(ask: Ask): AskSegment {
  if (ask.count > 0) {
    const commits = ask.count === 1 ? "commit" : "commits";
    return quote(`${ask.count} ${commits} since your review`);
  }
  return quote("nothing was pushed since your review");
}

function reviewSegments(ask: Ask): AskSegment[] {
  if (ask.person !== null) {
    return [strong(ask.person.login), text("asked you to review")];
  }
  return [strong("You were asked to review")];
}

function reviewAgainSegments(ask: Ask): AskSegment[] {
  const head: AskSegment[] =
    ask.person !== null
      ? [strong(ask.person.login), text("asked you to review again")]
      : [strong("You were asked to review again")];
  return [...head, reviewAgainQuote(ask)];
}

function teamReviewSegments(ask: Ask): AskSegment[] {
  const teams = joinNames(ask.names);
  if (ask.person !== null) {
    return [
      strong(ask.person.login),
      text("asked"),
      text(teams.length > 0 ? teams : "your team"),
      text("to review"),
    ];
  }
  if (teams.length > 0) return [strong(teams), text("was asked to review")];
  return [strong("Your team was asked to review")];
}

function changesSegments(ask: Ask): AskSegment[] {
  const segments: AskSegment[] =
    ask.person !== null
      ? [strong(ask.person.login), text("requested changes")]
      : [strong("Changes were requested")];
  if (ask.excerpt !== null && ask.excerpt !== "") segments.push(quote(ask.excerpt));
  if (ask.count > 0) {
    const commits = ask.count === 1 ? "commit" : "commits";
    if (segments.some((segment) => segment.kind === "quote")) segments.push(text(", and"));
    segments.push(quote(`${ask.count} ${commits} since`));
  }
  return segments;
}

function checksFailedSegments(ask: Ask): AskSegment[] {
  const segments: AskSegment[] = [];
  if (ask.count > 0) {
    const checks = ask.count === 1 ? "check" : "checks";
    segments.push(strong(`${ask.count} ${checks} failed`));
  } else {
    segments.push(strong("Checks failed"));
  }
  if (ask.names.length > 0) segments.push(quote(ask.names.join(", ")));
  return segments;
}

function baseBranchSegment(context: AskContext): AskSegment {
  const branch = context.baseBranch?.trim() ?? "";
  return branch.length > 0 ? code(branch) : text("the base branch");
}

function blockedSegments(ask: Ask): AskSegment[] {
  const segments: AskSegment[] = [strong("A branch rule blocks the merge")];
  if (ask.count > 0) {
    const threads = ask.count === 1 ? "thread is" : "threads are";
    segments.push(quote(`${ask.count} ${threads} still open`));
  }
  return segments;
}

function readySegments(ask: Ask): AskSegment[] {
  if (ask.names.length === 0) {
    return [strong("Ready to merge"), quote("no approval needed")];
  }
  const segments: AskSegment[] = [strong(`Approved by ${joinNames(ask.names)}`)];
  segments.push(...excerptSegments(ask));
  return segments;
}

function lineSegments(ask: Ask, context: AskContext): AskSegment[] {
  switch (ask.kind) {
    case "mention":
    case "reply":
    case "thread":
    case "comment":
    case "follow_up":
      return conversationSegments(ask);
    case "review_requested":
      return reviewSegments(ask);
    case "review_again":
      return reviewAgainSegments(ask);
    case "unsubmitted_review":
      return [strong("You haven't submitted your review")];
    case "team_review":
      return teamReviewSegments(ask);
    case "changes_requested":
      return changesSegments(ask);
    case "checks_failed":
      return checksFailedSegments(ask);
    case "conflicts":
      return [strong("Conflicts with"), baseBranchSegment(context)];
    case "behind":
      return [strong("Out of date with"), baseBranchSegment(context)];
    case "blocked":
      return blockedSegments(ask);
    case "ready":
      return readySegments(ask);
    default:
      return [];
  }
}

function avatarPerson(ask: Ask): Person | null {
  switch (ask.kind) {
    case "unsubmitted_review":
    case "checks_failed":
    case "conflicts":
    case "behind":
    case "blocked":
      return null;
    default:
      return ask.person ?? (isConversationKind(ask.kind) ? GONE : null);
  }
}

/** Turn one ask into the avatar, line segments, count and time shown everywhere. */
export function askLine(ask: Ask, context: AskContext = {}): AskLine {
  const segments = lineSegments(ask, context);
  const countLabel =
    CONVERSATION_KINDS.has(ask.kind) && ask.count > 1 ? `${ask.count} comments` : null;
  const now = context.now ?? nowSeconds();
  const labelParts = [segmentLabel(segments)];
  if (countLabel !== null) labelParts.push(countLabel);
  return {
    person: avatarPerson(ask),
    segments,
    label: labelParts.join(", "),
    countLabel,
    time: formatShortTime(ask.at, now),
    at: ask.at,
  };
}
