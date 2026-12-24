import type { Ask, AskKind, Person, Waiting } from "@/api/types";
import { formatShortTime, nowSeconds } from "./format";
import { DELETED_ACCOUNT } from "./names";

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

export type AskTone = "default" | "danger" | "success";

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
  readonly icon: AskIcon;
  readonly tone: AskTone;
  readonly person: Person | null;
  readonly segments: readonly AskSegment[];
  /** The same line as one plain sentence, for screen readers and titles. */
  readonly label: string;
  /** Stands before the time, for example "3 comments". */
  readonly countLabel: string | null;
  readonly time: string;
  readonly at: number;
}

export interface WaitingContext {
  readonly now?: number;
  readonly author?: string | null;
}

export interface WaitingLine {
  readonly icon: "hourglass";
  readonly segments: readonly AskSegment[];
  readonly label: string;
}

export const WAITING_EMPTY_TEXT = "GitHub is still working out whether it can be merged";

const CONVERSATION_KINDS: ReadonlySet<AskKind> = new Set([
  "mention",
  "reply",
  "thread",
  "comment",
  "follow_up",
]);

/** Whether an ask is about a conversation, which can be marked as done. */
export function isConversationKind(kind: AskKind): boolean {
  return CONVERSATION_KINDS.has(kind);
}

const ASK_LOOK: Record<AskKind, { icon: AskIcon; tone: AskTone }> = {
  mention: { icon: "at-sign", tone: "default" },
  reply: { icon: "reply", tone: "default" },
  thread: { icon: "message-square", tone: "default" },
  comment: { icon: "message-square", tone: "default" },
  follow_up: { icon: "message-square", tone: "default" },
  review_requested: { icon: "eye", tone: "default" },
  review_again: { icon: "eye", tone: "default" },
  unsubmitted_review: { icon: "pencil", tone: "default" },
  team_review: { icon: "users", tone: "default" },
  changes_requested: { icon: "hand", tone: "default" },
  checks_failed: { icon: "circle-x", tone: "danger" },
  conflicts: { icon: "triangle-alert", tone: "danger" },
  behind: { icon: "arrow-down-to-line", tone: "default" },
  blocked: { icon: "lock", tone: "default" },
  ready: { icon: "circle-check", tone: "success" },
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
      return ask.person;
  }
}

/** Turn one ask into the icon, avatar, line segments, count and time shown everywhere. */
export function askLine(ask: Ask, context: AskContext = {}): AskLine {
  const look = ASK_LOOK[ask.kind];
  const segments = lineSegments(ask, context);
  const countLabel =
    CONVERSATION_KINDS.has(ask.kind) && ask.count > 1 ? `${ask.count} comments` : null;
  const now = context.now ?? nowSeconds();
  const labelParts = [segmentLabel(segments)];
  if (countLabel !== null) labelParts.push(countLabel);
  return {
    icon: look.icon,
    tone: look.tone,
    person: avatarPerson(ask),
    segments,
    label: labelParts.join(", "),
    countLabel,
    time: formatShortTime(ask.at, now),
    at: ask.at,
  };
}

function reviewerNames(waiting: Waiting): string {
  return joinNames(waiting.reviewers.map((reviewer) => reviewer.name));
}

/** Turn one waiting item into its hourglass line. */
export function waitingLine(waiting: Waiting, context: WaitingContext = {}): WaitingLine {
  const now = context.now ?? nowSeconds();
  let message: string;
  switch (waiting.kind) {
    case "review": {
      const names = reviewerNames(waiting);
      message = names.length > 0 ? `Waiting for ${names}` : "Needs another approval";
      if (waiting.since !== null) {
        message += `, asked ${formatShortTime(waiting.since, now)} ago`;
      }
      break;
    }
    case "nobody_asked":
      message = "Nobody was asked to review it yet";
      break;
    case "checks":
      message = `${waiting.done} of ${waiting.total} checks finished`;
      break;
    case "auto_merge":
      message = "Merges by itself once everything passes";
      break;
    case "maintainer":
      message = "A maintainer has to merge it";
      break;
    case "queue":
      message = `Number ${waiting.done} in the merge queue`;
      break;
    case "author": {
      const author = context.author ?? "the author";
      message = `Waiting for ${author} to act on your review`;
      break;
    }
    default:
      message = "";
  }
  return {
    icon: "hourglass",
    segments: [text(message)],
    label: message,
  };
}
