import type { AskKind, CheckState, ReviewerProgress } from "@/api/types";
import type { OsName } from "./platform";
import type { PaneStatId } from "./pullRequestStats";
import type { StateKind, StandingKind } from "./signals";
import type { Tone } from "./tones";
import type { WorkStatId } from "./workStats";

export type GuidePartId =
  | "new"
  | "state"
  | "title"
  | "threads"
  | "reviewers"
  | "checks"
  | "standing"
  | "about"
  | "asks";

export interface GuideEntry {
  /** One to four words, for the legend and for screen readers. */
  readonly short: string;
  readonly text: string;
}

export interface GuideTextPart {
  readonly text: string;
  readonly bold: boolean;
}

/** Split the `**bold**` markers of a guide text into pieces. */
export function splitGuideText(input: string): readonly GuideTextPart[] {
  const parts: GuideTextPart[] = [];
  let index = 0;
  while (index < input.length) {
    const start = input.indexOf("**", index);
    if (start < 0) {
      parts.push({ text: input.slice(index), bold: false });
      break;
    }
    const end = input.indexOf("**", start + 2);
    if (end < 0) {
      parts.push({ text: input.slice(index), bold: false });
      break;
    }
    if (start > index) parts.push({ text: input.slice(index, start), bold: false });
    parts.push({ text: input.slice(start + 2, end), bold: true });
    index = end + 2;
  }
  return parts;
}

/** The same text without the markers, for tooltips. */
export function plainGuideText(input: string): string {
  return splitGuideText(input)
    .map((part) => part.text)
    .join("");
}

export const GUIDE_PAGE = { title: "Guide", summary: "How to read PRism" } as const;

export const GUIDE_LEGEND = {
  button: "What the icons mean",
  headings: {
    state: "State",
    asks: "What it asks of you",
    threads: "Threads",
    reviewers: "Reviewers",
    checks: "Checks",
  },
  foot: "Filled is new, outlined you've seen.",
  link: "Open the guide",
} as const;

export interface GuideSection {
  readonly id: string;
  readonly jump: string;
  readonly heading: string;
  readonly intro: string;
}

export const GUIDE_SECTIONS: readonly GuideSection[] = [
  {
    id: "row",
    jump: "A row",
    heading: "A row, part by part",
    intro:
      "Every list shows a pull request like this. Point at an explanation to see which part it's about. In the lists, point at an icon to see what it means.",
  },
  {
    id: "state",
    jump: "State",
    heading: "State",
    intro:
      "The icon in front of a title is the state on GitHub, in GitHub's shapes and colours. The label below the title says where it stands, and since when.",
  },
  {
    id: "asks",
    jump: "What it asks of you",
    heading: "What it asks of you",
    intro:
      "Each line below the title is one thing that needs you. A filled icon is new, an outlined one you've seen.",
  },
  {
    id: "new-seen",
    jump: "New and seen",
    heading: "New and seen",
    intro:
      "The dot, the numbers on PRism's icons and the notifications always go together.",
  },
  {
    id: "signals",
    jump: "Threads and reviews",
    heading: "Threads, reviewers and checks",
    intro:
      "These three say how far the review is. Every number is what's done out of all, and it's green once everything is.",
  },
  {
    id: "sections",
    jump: "Sections",
    heading: "Sections of the inbox",
    intro:
      'The inbox puts every pull request into one section, by what happens next. "Open all" at the right of a section opens its pull requests on GitHub.',
  },
  {
    id: "colours",
    jump: "Colours",
    heading: "Colours",
    intro: "A colour means the same everywhere.",
  },
  {
    id: "opened",
    jump: "Opened",
    heading: "An opened pull request",
    intro:
      "A click on a row opens it next to the list. On top are its state and its label, then threads, reviewers and checks, and its stats. Below, what needs you comes first. PRism only reads: you reply, review and merge on GitHub. An arrow means that it opens in your browser.",
  },
  {
    id: "stats",
    jump: "Stats",
    heading: "Stats about your work",
    intro:
      "The page Stats shows how you're doing over the time you choose, compared with the same time before. The last bar of a chart is pale because its day, week or month isn't over yet. Bots never count.",
  },
];

export const GUIDE_PART_ORDER: readonly GuidePartId[] = [
  "new",
  "state",
  "title",
  "threads",
  "reviewers",
  "checks",
  "standing",
  "about",
  "asks",
];

export const GUIDE_PARTS: Record<GuidePartId, { readonly name: string; readonly text: string }> = {
  new: {
    name: "Something new",
    text: "The dot stays until you've seen what's new, and so does the bold title.",
  },
  state: {
    name: "Its state on GitHub",
    text: "Open, draft, in the merge queue, merged or closed.",
  },
  title: {
    name: "The title and its labels",
    text: "The labels are the ones on GitHub, in their colours.",
  },
  threads: {
    name: "Threads",
    text: "How many review threads are resolved. The tall part of the bar waits for your answer.",
  },
  reviewers: {
    name: "Reviewers",
    text: "Who was asked or has reviewed, and how many of them approved.",
  },
  checks: {
    name: "Checks",
    text: "How many checks passed.",
  },
  standing: {
    name: "Where it stands",
    text: "What's going on with it, and since when. Here, a reviewer asked for changes 4 hours ago.",
  },
  about: {
    name: "What it is",
    text: "The repository and number, who opened it and when, the lines added and removed, and the files.",
  },
  asks: {
    name: "What it asks of you",
    text: "One line for each: who, where, what they wrote and when. A click takes you there.",
  },
};

export const GUIDE_STATE_ORDER: readonly StateKind[] = [
  "open",
  "draft",
  "queued",
  "merged",
  "closed",
];

export const GUIDE_STATES: Record<StateKind, GuideEntry> = {
  open: { short: "Open", text: "It's open, and not a draft." },
  draft: { short: "Draft", text: "The author is still working on it." },
  queued: {
    short: "In the merge queue",
    text: "It's in the merge queue. GitHub merges it when its turn comes.",
  },
  merged: { short: "Merged", text: "Its changes are in the branch it was meant for." },
  closed: { short: "Closed", text: "It was closed without being merged." },
};

export const GUIDE_STATE_BOXES = {
  icon: { head: "The icon" },
  label: {
    head: "The label",
    foot: "The time is how long it's been like that. A narrow list shows it in the tooltip only.",
  },
} as const;

export const GUIDE_STANDING_ORDER: readonly StandingKind[] = [
  "draft",
  "ready_for_review",
  "in_review",
  "changes_requested",
  "conflicts",
  "approved",
  "ready_to_merge",
  "queued",
  "merged",
  "closed",
];

export const GUIDE_STANDINGS: Record<StandingKind, string> = {
  draft: "It's not ready for review yet.",
  ready_for_review: "Nobody has reviewed it yet.",
  in_review: "Someone has reviewed it, but an approval is still missing.",
  changes_requested: "A reviewer wants changes first.",
  conflicts: "It can't be merged until its conflicts are resolved.",
  approved: "It's approved. If something is still missing, the tooltip says what.",
  ready_to_merge: "Yours, and nothing is left but to merge it.",
  queued: "It's in the merge queue, and this is its place.",
  merged: "How long ago it was merged.",
  closed: "How long ago it was closed.",
};

export function guideAskEntry(kind: AskKind): GuideEntry {
  const entry = GUIDE_ASKS[kind];
  if ("like" in entry) return guideAskEntry(entry.like);
  return entry;
}

export function guideReviewerEntry(progress: ReviewerProgress): GuideEntry {
  const entry = GUIDE_REVIEWERS[progress];
  if ("like" in entry) return guideReviewerEntry(entry.like);
  return entry;
}

export const GUIDE_ASKS: Record<AskKind, GuideEntry | { readonly like: AskKind }> = {
  mention: { short: "Mentioned you", text: "Someone **mentioned** you." },
  reply: { short: "Replied", text: "Someone **replied** in a thread you're in." },
  thread: {
    short: "Commented",
    text: "Someone **commented** on your pull request, or in a conversation you're in.",
  },
  comment: { like: "thread" },
  follow_up: { like: "thread" },
  review_requested: {
    short: "Asked to review",
    text: "You were **asked to review**, or to look again after changes.",
  },
  review_again: { like: "review_requested" },
  team_review: { short: "Your team was asked", text: "One of **your teams** was asked to review." },
  unsubmitted_review: {
    short: "Not submitted yet",
    text: "You started a review and **haven't submitted** it.",
  },
  changes_requested: {
    short: "Changes requested",
    text: "A reviewer **requested changes** on your pull request.",
  },
  checks_failed: { short: "Checks failed", text: "**Checks failed** on your pull request." },
  conflicts: {
    short: "Conflicts",
    text: "It has **conflicts** with the branch it's meant for.",
  },
  behind: {
    short: "Out of date",
    text: "It's **out of date**, and a branch rule wants it up to date.",
  },
  blocked: { short: "Blocked by a rule", text: "A **branch rule** blocks the merge." },
  ready: { short: "Ready to merge", text: "Nothing is left but to **merge** it." },
};

export interface GuideAskBox {
  readonly id: "reply" | "review" | "way" | "good";
  readonly head: string;
  readonly foot: string;
  /** The kinds without `like`, in the order shown. */
  readonly kinds: readonly AskKind[];
}

export const GUIDE_ASK_BOXES: readonly GuideAskBox[] = [
  {
    id: "reply",
    head: "Someone waits for your answer",
    kinds: ["mention", "reply", "thread"],
    foot: "It leaves the list when you reply, react with an emoji, or someone resolves the thread. If no answer is needed, mark it as done. On someone else's pull request, a general comment that doesn't mention you is gone once you've seen it.",
  },
  {
    id: "review",
    head: "Your review",
    kinds: ["review_requested", "team_review", "unsubmitted_review"],
    foot: "It leaves the list when you submit your review. What was asked of a team is gone once anyone in it has reviewed.",
  },
  {
    id: "way",
    head: "In the way of your pull request",
    kinds: ["changes_requested", "checks_failed", "conflicts", "behind", "blocked"],
    foot: "It leaves the list when that's fixed, or when you ask the reviewer to look again.",
  },
  {
    id: "good",
    head: "Good news",
    kinds: ["ready"],
    foot: "It leaves the list when it's merged.",
  },
];

export const GUIDE_WAITING_BOX = {
  head: "Nothing to do",
  short: "Waiting",
  text: "Nothing needs you. The line says **what it's waiting for**, and since when.",
} as const;

export interface GuideNewSeenLine {
  readonly id: "new" | "number" | "icon" | "seen";
  readonly short: string;
  readonly text: string;
}

export function guideNewSeen(os: OsName): readonly GuideNewSeenLine[] {
  return [
    {
      id: "new",
      short: "New",
      text: "**The dot** and a bold title are there while something is new.",
    },
    {
      id: "number",
      short: "Inbox",
      text: "**The number** beside Inbox and on the app icon is how many pull requests have a dot.",
    },
    iconLine(os),
    {
      id: "seen",
      short: "Seen",
      text: "**Seen**: opening a pull request is enough. A conversation has to be on screen for a moment. It stays in the list until it's answered or done.",
    },
  ];
}

function iconLine(os: OsName): GuideNewSeenLine {
  switch (os) {
    case "macos":
      return {
        id: "icon",
        short: "Icon",
        text: "**The icon** in the menu bar shows the same number. A click lists these pull requests, and the ones that wait for you.",
      };
    case "windows":
      return {
        id: "icon",
        short: "Icon",
        text: "**The icon** next to the clock shows the same number. A right click lists these pull requests, and the ones that wait for you.",
      };
    case "linux":
      return {
        id: "icon",
        short: "Icon",
        text: "**The icon** in the top bar or panel shows the same number. A right click lists these pull requests, and the ones that wait for you.",
      };
  }
}

export const GUIDE_NEW_SEEN_FOOT = {
  text: "What gets a dot is up to you:",
  link: "Inbox and notifications",
  to: "/settings/inbox",
} as const;

export const GUIDE_THREAD_ORDER = ["you", "open", "resolved"] as const;

export const GUIDE_THREADS: Record<"you" | "open" | "resolved", GuideEntry> = {
  you: { short: "Needs you", text: "**Needs you**: it waits for your answer." },
  open: { short: "Open", text: "**Open**: it waits for someone else." },
  resolved: { short: "Resolved", text: "**Resolved**: nothing is left to do." },
};

export const GUIDE_THREADS_TOTAL = {
  short: "Threads resolved",
  text: "7 of 12 threads are resolved.",
} as const;

export const GUIDE_THREADS_FOOT =
  "The longer the bar, the more threads. Eight or more fill it.";

export const GUIDE_REVIEWER_ORDER: readonly ReviewerProgress[] = [
  "approved",
  "changes_requested",
  "commented",
  "pending",
  "dismissed",
];

export const GUIDE_REVIEWERS: Record<
  ReviewerProgress,
  GuideEntry | { readonly like: ReviewerProgress }
> = {
  approved: { short: "Approved", text: "This reviewer **approved** it." },
  changes_requested: { short: "Wants changes", text: "This reviewer **requested changes**." },
  commented: {
    short: "Commented",
    text: "This reviewer **commented** without approving or requesting changes.",
  },
  pending: {
    short: "Not reviewed yet",
    text: "This reviewer was asked and **hasn't reviewed** yet, or the review was dismissed.",
  },
  dismissed: { like: "pending" },
};

export const GUIDE_REVIEWER_EXTRAS = {
  ring: { short: "You", text: "The ring is **you**." },
  team: { short: "A team", text: "A square is **a team**." },
  count: { short: "Approvals", text: "1 of 3 approved. Bots don't count." },
} as const;

export const GUIDE_CHECK_ORDER: readonly CheckState[] = ["passed", "running", "failed", "none"];

export const GUIDE_CHECKS: Record<CheckState, GuideEntry> = {
  passed: { short: "Passed", text: "All of them **passed**." },
  running: { short: "Running", text: "Still **running**. The ring fills up as they finish." },
  failed: {
    short: "Failed",
    text: "Some **failed**. The number beside it is how many passed.",
  },
  none: { short: "Not started yet", text: "None has **started** yet." },
};

/** Only in the list of checks of an opened pull request. */
export const GUIDE_CHECK_SKIPPED: GuideEntry = {
  short: "Skipped",
  text: "In an opened pull request: **skipped**, or finished without passing or failing. It counts as passed.",
};

export const GUIDE_CHECKS_FOOT = "Without checks there's no sign.";

export const GUIDE_SIGNAL_BOXES = {
  threads: { head: "Threads" },
  reviewers: { head: "Reviewers" },
  checks: { head: "Checks" },
} as const;

export const GUIDE_SECTION_BOXES = {
  needsYou: { head: "They need you" },
  others: {
    head: "Nothing to do for you yet",
    foot: "Their order, and which of them you see, is up to you. Open the view options of the inbox, drag a section to move it, and switch off what you don't need.",
  },
} as const;

export const GUIDE_TONE_ORDER: readonly Tone[] = [
  "talk",
  "review",
  "go",
  "stop",
  "moving",
  "merged",
  "quiet",
];

export const GUIDE_TONES: Record<Tone, { readonly name: string; readonly text: string }> = {
  talk: {
    name: "Your accent colour",
    text: "Something is new, or a conversation waits for you.",
  },
  review: { name: "Blue", text: "A review is asked for or going on." },
  go: { name: "Green", text: "Open, or done: approved, passed, resolved. Lines added." },
  stop: {
    name: "Red",
    text: "In the way: changes requested, failed checks, conflicts. Closed. Lines removed.",
  },
  moving: {
    name: "Amber",
    text: "Under way, such as running checks, or waiting for a week or more.",
  },
  merged: { name: "Purple", text: "Merged." },
  quiet: { name: "Grey", text: "A draft, or nothing to do." },
};

export const GUIDE_PANE_STATS: Record<PaneStatId, string> = {
  age: "From opening it until now, or until it was merged or closed.",
  first_review: "From being ready for review until someone else's first review.",
  answers: "How long someone else's answer in a thread takes. Half of them came faster.",
  oldest_thread: "How long the oldest open thread has been open. Amber after a week.",
  resolved: "How many of the review threads are resolved.",
  comments: "What people wrote, in threads and beside them. Bots don't count.",
  reviews: "How many were submitted, and what they said.",
  people: "Everyone who commented or reviewed, without bots.",
};

export const GUIDE_OPENED_BOXES = {
  times: {
    head: "Times",
    foot: "A stat without a value is left out, except the first review: a dash means nobody yet.",
  },
  counts: { head: "Counts" },
} as const;

export const GUIDE_WORK_STATS: Record<WorkStatId, string> = {
  merged: "Your pull requests that were merged.",
  reviewed: "Other people's pull requests you reviewed. Each counts once.",
  first_try:
    "The share of your merged ones where nobody requested changes, out of those someone else reviewed.",
  merge_time: "From being ready for review until it's merged.",
  first_review: "From being ready for review until someone else's first review.",
  answer: "From being asked by name until you review.",
};

export interface GuideWorkBox {
  readonly head: string;
  readonly stats: readonly WorkStatId[];
  readonly foot: string;
}

export const GUIDE_WORK_BOXES: readonly GuideWorkBox[] = [
  {
    head: "How much",
    stats: ["merged", "reviewed", "first_try"],
    foot: "Below each number is the change from the time before. Green is better, amber is worse. Fewer merged or reviewed is neither, so it's grey.",
  },
  {
    head: "How long it takes",
    stats: ["merge_time", "first_review", "answer"],
    foot: "Each is the median: half took longer, half didn't. One slow pull request changes little.",
  },
];
