import type {
  CommentDetail,
  Event,
  EventKind,
  PullRequestDetail,
  ReviewState,
  Row,
  StreamEntry,
} from "@/api/types";
import { reviewLabel } from "./pullRequestAsks";
import type { Tone } from "./tones";

export type TimelineIconName =
  | "git-pull-request"
  | "git-pull-request-draft"
  | "git-pull-request-closed"
  | "eye"
  | "git-commit-horizontal"
  | "hand"
  | "circle-check"
  | "message-square"
  | "circle-slash"
  | "git-merge"
  | "pencil"
  | "refresh"
  | "circle-dot";

export interface TimelinePart {
  readonly text: string;
  readonly strong?: boolean;
  readonly tone?: Tone;
}

export interface TimelineLine {
  readonly id: string;
  readonly kind: "opened" | "commits" | "event" | "review";
  readonly at: number;
  readonly icon: TimelineIconName;
  readonly tone: Tone;
  readonly parts: readonly TimelinePart[];
  /** The same line as one plain sentence, for screen readers and tests. */
  readonly label: string;
  readonly actor: string | null;
  readonly commits?: readonly Event[];
  readonly review?: ReviewState;
}

interface RawOpened {
  readonly type: "opened";
  readonly at: number;
  readonly order: number;
  readonly actor: string | null;
}

interface RawEvent {
  readonly type: "event";
  readonly at: number;
  readonly order: number;
  readonly event: Event;
}

interface RawReview {
  readonly type: "review";
  readonly at: number;
  readonly order: number;
  readonly review: ReviewState;
  readonly comment: CommentDetail;
}

type RawTimelineEntry = RawOpened | RawEvent | RawReview;

function joinParts(parts: readonly TimelinePart[]): string {
  return parts.map((part) => part.text).join("");
}

function actorSaying(actor: string | null, phrase: string): TimelinePart[] {
  if (actor === null) return [{ text: phrase.charAt(0).toUpperCase() + phrase.slice(1) }];
  return [{ text: actor, strong: true }, { text: ` ${phrase}` }];
}

function reviewerName(event: Event): string {
  const name = event.reviewer?.name ?? "";
  return name.trim();
}

function reviewRequestParts(event: Event): TimelinePart[] {
  const actor = event.actor?.login ?? null;
  const name = reviewerName(event);
  if (name === "") return actorSaying(actor, "requested a review");
  if (actor === null) return [{ text: "Review requested from " }, { text: name }];
  return [{ text: actor, strong: true }, { text: " asked " }, { text: name }];
}

function eventParts(event: Event): TimelinePart[] {
  const actor = event.actor?.login ?? null;
  const name = reviewerName(event);
  switch (event.kind) {
    case "committed": {
      const text = event.text?.trim() ?? "";
      if (text !== "") return [{ text }];
      return [{ text: actor === null ? "Committed" : `${actor} committed` }];
    }
    case "force_pushed":
      return actorSaying(actor, event.text ? `force-pushed: ${event.text}` : "force-pushed");
    case "marked_ready":
      return actorSaying(actor, "marked it ready for review");
    case "marked_draft":
      return actorSaying(actor, "converted it to a draft");
    case "review_requested":
      return reviewRequestParts(event);
    case "review_request_removed": {
      const suffix = name === "" ? "removed a review request" : `removed the review request for ${name}`;
      return actorSaying(actor, suffix);
    }
    case "review_dismissed": {
      const suffix = name === "" ? "dismissed a review" : `dismissed ${name}'s review`;
      return actorSaying(actor, suffix);
    }
    case "auto_merge_enabled":
      return actorSaying(actor, "enabled auto-merge");
    case "auto_merge_disabled":
      return actorSaying(actor, "disabled auto-merge");
    case "queued":
      return actorSaying(actor, "added it to the merge queue");
    case "dequeued":
      return actorSaying(actor, "removed it from the merge queue");
    case "merged":
      return actorSaying(actor, "merged it");
    case "closed":
      return actorSaying(actor, "closed it");
    case "reopened":
      return actorSaying(actor, "reopened it");
  }
}

function eventIcon(event: Event): TimelineIconName {
  switch (event.kind) {
    case "committed":
    case "force_pushed":
      return "git-commit-horizontal";
    case "marked_ready":
      return "git-pull-request";
    case "marked_draft":
      return "git-pull-request-draft";
    case "review_requested":
    case "review_request_removed":
      return "eye";
    case "review_dismissed":
      return "circle-slash";
    case "closed":
      return "git-pull-request-closed";
    case "queued":
    case "dequeued":
    case "auto_merge_enabled":
    case "auto_merge_disabled":
    case "merged":
      return "git-merge";
    case "reopened":
      return "refresh";
  }
}

function eventTone(kind: EventKind): Tone {
  switch (kind) {
    case "reopened":
    case "marked_ready":
      return "go";
    case "review_requested":
    case "review_request_removed":
      return "review";
    case "closed":
      return "stop";
    case "merged":
      return "merged";
    case "queued":
    case "dequeued":
    case "auto_merge_enabled":
    case "auto_merge_disabled":
      return "moving";
    case "committed":
    case "force_pushed":
    case "marked_draft":
    case "review_dismissed":
      return "quiet";
  }
}

function reviewTone(review: ReviewState): Tone {
  switch (review) {
    case "approved":
      return "go";
    case "changes_requested":
      return "stop";
    case "commented":
      return "review";
    case "dismissed":
    case "unsubmitted":
      return "quiet";
  }
}

function reviewIcon(review: ReviewState): TimelineIconName {
  switch (review) {
    case "approved":
      return "circle-check";
    case "changes_requested":
      return "hand";
    case "commented":
      return "message-square";
    case "dismissed":
      return "circle-slash";
    case "unsubmitted":
      return "pencil";
  }
}

function openedLine(entry: RawOpened): TimelineLine {
  const parts: TimelinePart[] =
    entry.actor === null
      ? [{ text: "Opened" }]
      : [{ text: "Opened by " }, { text: entry.actor, strong: true }];
  return {
    id: `opened-${entry.at}`,
    kind: "opened",
    at: entry.at,
    icon: "git-pull-request",
    tone: "go",
    parts,
    label: joinParts(parts),
    actor: entry.actor,
  };
}

function singleCommitLine(entry: RawEvent, index: number): TimelineLine {
  const parts = eventParts(entry.event);
  return {
    id: `commit-${entry.at}-${index}`,
    kind: "event",
    at: entry.at,
    icon: "git-commit-horizontal",
    tone: "quiet",
    parts,
    label: joinParts(parts),
    actor: entry.event.actor?.login ?? null,
  };
}

function commitGroupLine(entries: readonly RawEvent[]): TimelineLine {
  const first = entries[0];
  if (first === undefined) throw new Error("commit group needs a commit");
  const actor = first.event.actor?.login ?? null;
  const count = entries.length;
  const parts: TimelinePart[] =
    actor === null
      ? [{ text: `${count} commits` }]
      : [{ text: `${count} commits by ` }, { text: actor, strong: true }];
  const last = entries[entries.length - 1] ?? first;
  return {
    id: `commits-${first.at}-${actor ?? "deleted"}`,
    kind: "commits",
    at: last.at,
    icon: "git-commit-horizontal",
    tone: "quiet",
    parts,
    label: joinParts(parts),
    actor,
    commits: entries.map((entry) => entry.event),
  };
}

function eventLine(entry: RawEvent, index: number): TimelineLine {
  const parts = eventParts(entry.event);
  return {
    id: `event-${entry.at}-${index}`,
    kind: "event",
    at: entry.at,
    icon: eventIcon(entry.event),
    tone: eventTone(entry.event.kind),
    parts,
    label: joinParts(parts),
    actor: entry.event.actor?.login ?? null,
  };
}

function reviewLine(entry: RawReview, index: number): TimelineLine {
  const actor = entry.comment.author?.login ?? null;
  const stateLabel = reviewLabel(entry.review);
  const parts: TimelinePart[] = [
    ...(actor === null ? [{ text: "A review was" }] : [{ text: actor, strong: true }]),
    { text: ` ${stateLabel}`, tone: reviewTone(entry.review) },
  ];
  return {
    id: `review-${entry.comment.id}-${index}`,
    kind: "review",
    at: entry.at,
    icon: reviewIcon(entry.review),
    tone: reviewTone(entry.review),
    parts,
    label: joinParts(parts),
    actor,
    review: entry.review,
  };
}

function repeatedAction(event: Event): string {
  switch (event.kind) {
    case "committed":
      return "committed";
    case "force_pushed":
      return "force-pushed";
    case "marked_ready":
      return "marked it ready for review";
    case "marked_draft":
      return "converted it to a draft";
    case "review_requested":
      return "requested a review";
    case "review_request_removed":
      return "removed a review request";
    case "review_dismissed":
      return "dismissed a review";
    case "auto_merge_enabled":
      return "enabled auto-merge";
    case "auto_merge_disabled":
      return "disabled auto-merge";
    case "queued":
      return "added it to the merge queue";
    case "dequeued":
      return "removed it from the merge queue";
    case "merged":
      return "merged it";
    case "closed":
      return "closed it";
    case "reopened":
      return "reopened it";
  }
}

function nameList(names: readonly string[]): string {
  const first = names[0] ?? "";
  if (names.length === 1) return first;
  if (names.length === 2) return `${first} and ${names[1] ?? ""}`;
  return `${first}, ${names[1] ?? ""} and ${names.length - 2} more`;
}

function capitalized(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

function repeatedEventLine(entries: readonly RawEvent[], index: number): TimelineLine {
  const first = entries[0];
  if (first === undefined) throw new Error("event group needs an event");
  const last = entries[entries.length - 1] ?? first;
  const actor = first.event.actor?.login ?? null;
  const count = entries.length;
  if (first.event.kind === "review_requested") {
    const names: string[] = [];
    for (const entry of entries) {
      const name = reviewerName(entry.event);
      if (name !== "" && !names.includes(name)) names.push(name);
    }
    let suffix: string;
    if (names.length === 0) suffix = `requested a review ${count} times`;
    else if (names.length === 1 && count > 1) {
      suffix = `asked ${names[0] ?? ""} ${count} times`;
    } else suffix = `asked ${nameList(names)}`;
    const parts: TimelinePart[] = actor === null
      ? [{ text: capitalized(suffix) }]
      : [{ text: actor, strong: true }, { text: ` ${suffix}` }];
    return {
      id: `events-${first.at}-${index}`,
      kind: "event",
      at: last.at,
      icon: eventIcon(first.event),
      tone: eventTone(first.event.kind),
      parts,
      label: joinParts(parts),
      actor,
    };
  }
  const action = repeatedAction(first.event);
  const suffix = `${action} ${count} times`;
  const parts: TimelinePart[] = actor === null
    ? [{ text: capitalized(suffix) }]
    : [{ text: actor, strong: true }, { text: ` ${suffix}` }];
  return {
    id: `events-${first.at}-${index}`,
    kind: "event",
    at: last.at,
    icon: eventIcon(first.event),
    tone: eventTone(first.event.kind),
    parts,
    label: joinParts(parts),
    actor,
  };
}

function repeatedReviewLine(entries: readonly RawReview[], index: number): TimelineLine {
  const first = entries[0];
  if (first === undefined) throw new Error("review group needs a review");
  const last = entries[entries.length - 1] ?? first;
  const actor = first.comment.author?.login ?? null;
  const stateLabel = reviewLabel(first.review);
  const count = entries.length;
  const tone = reviewTone(first.review);
  const parts: TimelinePart[] =
    actor === null
      ? [{ text: `A review was ${stateLabel} ${count} times`, tone }]
      : [
          { text: actor, strong: true },
          { text: ` ${stateLabel} ${count} times`, tone },
        ];
  return {
    id: `reviews-${first.comment.id}-${index}`,
    kind: "review",
    at: last.at,
    icon: reviewIcon(first.review),
    tone: reviewTone(first.review),
    parts,
    label: joinParts(parts),
    actor,
    review: first.review,
  };
}

function sameRepeatedEvent(a: RawTimelineEntry, b: RawTimelineEntry): boolean {
  if (a.type !== "event" || b.type !== "event") return false;
  if (a.event.kind === "committed" || b.event.kind === "committed") return false;
  if (a.event.kind !== b.event.kind) return false;
  return (a.event.actor?.login ?? null) === (b.event.actor?.login ?? null);
}

function sameRepeatedReview(a: RawTimelineEntry, b: RawTimelineEntry): boolean {
  if (a.type !== "review" || b.type !== "review") return false;
  if (a.review !== b.review) return false;
  return (a.comment.author?.login ?? null) === (b.comment.author?.login ?? null);
}

function rawEntries(row: Row, events: readonly Event[], stream: readonly StreamEntry[]): RawTimelineEntry[] {
  const raw: RawTimelineEntry[] = [
    { type: "opened", at: row.opened_at, order: 0, actor: row.author?.login ?? null },
  ];
  events.forEach((event, index) => {
    raw.push({ type: "event", at: event.at, order: 100 + index, event });
  });
  stream.forEach((entry, index) => {
    if (entry.kind !== "review" || entry.review === null) return;
    raw.push({
      type: "review",
      at: entry.comment.at,
      order: 10_000 + index,
      review: entry.review,
      comment: entry.comment,
    });
  });
  raw.sort((a, b) => a.at - b.at || a.order - b.order);
  return raw;
}

function isCommit(entry: RawTimelineEntry): entry is RawEvent {
  return entry.type === "event" && entry.event.kind === "committed";
}

function sameCommitActor(a: RawTimelineEntry, b: RawTimelineEntry): boolean {
  if (!isCommit(a) || !isCommit(b)) return false;
  return (a.event.actor?.login ?? null) === (b.event.actor?.login ?? null);
}

/** Events and reviews, oldest first, with repeated runs folded into one line. */
export function buildTimeline(detail: PullRequestDetail): readonly TimelineLine[] {
  const raw = rawEntries(detail.row, detail.events, detail.stream);
  const lines: TimelineLine[] = [];
  let index = 0;
  while (index < raw.length) {
    const entry = raw[index];
    if (entry === undefined) break;
    if (isCommit(entry)) {
      let end = index + 1;
      while (end < raw.length) {
        const next = raw[end];
        if (next === undefined || !sameCommitActor(entry, next)) break;
        end += 1;
      }
      const commits = raw.slice(index, end).filter(isCommit);
      if (commits.length === 1) {
        const only = commits[0];
        if (only !== undefined) lines.push(singleCommitLine(only, index));
      } else {
        lines.push(commitGroupLine(commits));
      }
      index = end;
      continue;
    }
    if (entry.type === "opened") {
      lines.push(openedLine(entry));
      index += 1;
      continue;
    }
    if (entry.type === "review") {
      let end = index + 1;
      while (end < raw.length) {
        const next = raw[end];
        if (next === undefined || !sameRepeatedReview(entry, next)) break;
        end += 1;
      }
      const reviews = raw.slice(index, end).filter((item): item is RawReview => item.type === "review");
      if (reviews.length > 1) lines.push(repeatedReviewLine(reviews, index));
      else lines.push(reviewLine(entry, index));
      index = end;
      continue;
    }
    let end = index + 1;
    while (end < raw.length) {
      const next = raw[end];
      if (next === undefined || !sameRepeatedEvent(entry, next)) break;
      end += 1;
    }
    const events = raw.slice(index, end).filter((item): item is RawEvent => item.type === "event");
    if (events.length > 1) lines.push(repeatedEventLine(events, index));
    else lines.push(eventLine(entry, index));
    index = end;
  }
  return lines;
}

export const TIMELINE_FOLD_AFTER = 15;

export interface TimelineClip {
  readonly visible: readonly TimelineLine[];
  readonly hidden: number;
}

export function clipTimeline(lines: readonly TimelineLine[], showEarlier: boolean): TimelineClip {
  if (showEarlier || lines.length <= TIMELINE_FOLD_AFTER) {
    return { visible: lines, hidden: 0 };
  }
  return {
    visible: lines.slice(-TIMELINE_FOLD_AFTER),
    hidden: lines.length - TIMELINE_FOLD_AFTER,
  };
}
