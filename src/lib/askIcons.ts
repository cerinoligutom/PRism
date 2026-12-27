import type { AskKind } from "@/api/types";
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
