import type { Component } from "vue";
import { CircleCheck, Eye, GitMerge, Hourglass, Reply, Timer } from "@lucide/vue";

import type { WorkStatId } from "@/lib/workStats";

export const WORK_STAT_ICONS: Record<WorkStatId, Component> = {
  merged: GitMerge,
  reviewed: Eye,
  first_try: CircleCheck,
  merge_time: Timer,
  first_review: Hourglass,
  answer: Reply,
};
