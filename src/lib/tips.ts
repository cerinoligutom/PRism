import type { AskKind, CheckOutcome, ThreadDetail } from "@/api/types";
import { formatExactTime, formatNumber } from "./format";
import {
  GUIDE_STANDINGS,
  GUIDE_STATES,
  GUIDE_THREADS,
  GUIDE_WAITING_BOX,
  guideAskEntry,
  plainGuideText,
} from "./guide";
import { threadStateText } from "./pullRequestAsks";
import {
  STATE_INFO,
  standingText,
  type Standing,
  type StandingKind,
  type StateKind,
} from "./signals";

/** What an icon says when you point at it. The explanations are the guide's, so the two agree. */
export interface Tip {
  readonly title?: string;
  readonly text: string;
  readonly note?: string;
}

export const DOT_TIP: Tip = { title: "New", text: "The dot stays until you've seen it." };

export const WAITING_TIP: Tip = { text: plainGuideText(GUIDE_WAITING_BOX.text) };

const LOOK_NOTE = {
  new: "Filled, because it's new.",
  seen: "Outlined, because you've seen it.",
  over: "Grey, because it no longer needs you.",
} as const;

export function askTip(kind: AskKind, look: keyof typeof LOOK_NOTE): Tip {
  return { text: plainGuideText(guideAskEntry(kind).text), note: LOOK_NOTE[look] };
}

export function stateTip(kind: StateKind): Tip {
  return { title: STATE_INFO[kind].word, text: GUIDE_STATES[kind].text };
}

/** Null for an approved one: its sentence says what's still missing. */
function standingMeaning(kind: StandingKind): string | null {
  switch (kind) {
    case "approved":
      return null;
    case "queued":
    case "merged":
    case "closed":
      return GUIDE_STATES[kind].text;
    default:
      return GUIDE_STANDINGS[kind];
  }
}

export function standingTip(state: Standing): Tip {
  const sentence = standingText(state);
  const meaning = standingMeaning(state.kind);
  const note = state.at === null ? undefined : formatExactTime(state.at);
  return meaning === null ? { text: sentence, note } : { title: sentence, text: meaning, note };
}

export function threadTip(thread: ThreadDetail): Tip {
  if (thread.state === "resolved") return { text: threadStateText(thread) };
  const entry = thread.state === "needs_you" ? GUIDE_THREADS.you : GUIDE_THREADS.open;
  return { text: plainGuideText(entry.text) };
}

/** Some share an icon: a cross, a ring or a dash. */
const CHECK_TEXT: Record<CheckOutcome, string> = {
  failed: "It failed.",
  action_required: "It needs something done on GitHub first.",
  cancelled: "It was cancelled before it finished.",
  running: "It's still running.",
  queued: "It hasn't started yet.",
  passed: "It passed.",
  neutral: "It finished without passing or failing. It counts as passed.",
  skipped: "It was skipped, so it checked nothing. It counts as passed.",
};

export function checkTip(outcome: CheckOutcome): Tip {
  return { text: CHECK_TEXT[outcome] };
}

/** For the number beside Inbox. */
export function newCountTip(count: number): Tip {
  return {
    text:
      count === 1
        ? "1 pull request has something new"
        : `${formatNumber(count)} pull requests have something new`,
  };
}
