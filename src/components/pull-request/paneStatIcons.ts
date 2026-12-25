import type { Component } from "vue";
import {
  Check,
  ClipboardCheck,
  Eye,
  GitMerge,
  GitPullRequest,
  GitPullRequestClosed,
  MessageSquare,
  MessagesSquare,
  Reply,
  Users,
} from "@lucide/vue";

import type { Row } from "@/api/types";
import type { PaneStat, PaneStatId } from "@/lib/pullRequestStats";

const ICONS: Record<PaneStatId, Component> = {
  age: GitPullRequest,
  first_review: Eye,
  answers: Reply,
  oldest_thread: MessageSquare,
  resolved: Check,
  comments: MessagesSquare,
  reviews: ClipboardCheck,
  people: Users,
};

const STATE_ICONS: Record<Row["state"], Component> = {
  open: GitPullRequest,
  merged: GitMerge,
  closed: GitPullRequestClosed,
};

export function statIcon(stat: PaneStat, state: Row["state"]): Component {
  if (stat.id === "age") return STATE_ICONS[state];
  return ICONS[stat.id];
}
