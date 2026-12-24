<script setup lang="ts">
import { computed, ref, type Component } from "vue";
import {
  CircleCheck,
  CircleDot,
  CircleSlash,
  Eye,
  GitCommitHorizontal,
  GitMerge,
  GitPullRequest,
  Hand,
  MessageSquare,
  Pencil,
  RefreshCw,
} from "@lucide/vue";

import type { Event } from "@/api/types";
import { formatNumber, formatShortTime } from "@/lib/format";
import {
  clipTimeline,
  type TimelineIconName,
  type TimelineLine,
  type TimelineTone,
} from "@/lib/pullRequestTimeline";
import LineChevron from "./LineChevron.vue";
import PaneBlock from "./PaneBlock.vue";

const props = defineProps<{
  lines: readonly TimelineLine[];
  now: number;
}>();

const showEarlier = ref(false);
const openGroups = ref<ReadonlySet<string>>(new Set());

const clip = computed(() => clipTimeline(props.lines, showEarlier.value));

const ICONS: Record<TimelineIconName, Component> = {
  "git-pull-request": GitPullRequest,
  eye: Eye,
  "git-commit-horizontal": GitCommitHorizontal,
  hand: Hand,
  "circle-check": CircleCheck,
  "message-square": MessageSquare,
  "circle-slash": CircleSlash,
  "git-merge": GitMerge,
  pencil: Pencil,
  refresh: RefreshCw,
  "circle-dot": CircleDot,
};

const TONE_CLASS: Record<TimelineTone, string> = {
  open: "c-open",
  approved: "c-approved",
  changes: "c-changes",
  draft: "c-draft",
  queued: "c-queued",
  merged: "c-merged",
};

function toneClass(tone: TimelineTone | undefined): string {
  return tone === undefined ? "" : TONE_CLASS[tone];
}

function isGroupOpen(id: string): boolean {
  return openGroups.value.has(id);
}

function toggleGroup(id: string): void {
  const next = new Set(openGroups.value);
  if (next.has(id)) next.delete(id);
  else next.add(id);
  openGroups.value = next;
}

function commitText(event: Event): string {
  const text = event.text?.trim() ?? "";
  return text === "" ? "Committed" : text;
}
</script>

<template>
  <PaneBlock
    id="timeline"
    data-jump-section="timeline"
    heading-id="timeline-title"
    label="Timeline"
  >
    <div v-if="showEarlier || clip.hidden > 0" class="timeline__more">
      <button
        type="button"
        class="text-button"
        :aria-expanded="showEarlier"
        @click="showEarlier = !showEarlier"
      >
        {{ showEarlier ? "Show fewer" : `Show ${formatNumber(clip.hidden)} earlier` }}
      </button>
    </div>

    <template v-for="line in clip.visible" :key="line.id">
      <button
        v-if="line.kind === 'commits'"
        type="button"
        class="event event--toggle"
        :aria-expanded="isGroupOpen(line.id)"
        @click="toggleGroup(line.id)"
      >
        <component :is="ICONS[line.icon]" class="icon" aria-hidden="true" />
        <span class="event__text event__text--fold">
          <span class="event__label">
            <template v-for="(part, index) in line.parts" :key="index">
              <b v-if="part.strong" :class="toneClass(part.tone)">{{ part.text }}</b>
              <span v-else :class="toneClass(part.tone)">{{ part.text }}</span>
            </template>
          </span>
          <LineChevron :open="isGroupOpen(line.id)" />
        </span>
        <time>{{ formatShortTime(line.at, now) }}</time>
      </button>
      <div v-else class="event">
        <component :is="ICONS[line.icon]" class="icon" aria-hidden="true" />
        <span class="event__text">
          <template v-for="(part, index) in line.parts" :key="index">
            <b v-if="part.strong" :class="toneClass(part.tone)">{{ part.text }}</b>
            <span v-else :class="toneClass(part.tone)">{{ part.text }}</span>
          </template>
        </span>
        <time>{{ formatShortTime(line.at, now) }}</time>
      </div>
      <template v-if="line.kind === 'commits' && isGroupOpen(line.id)">
        <div
          v-for="(commit, commitIndex) in line.commits"
          :key="`${line.id}-${commitIndex}`"
          class="event event--commit"
        >
          <GitCommitHorizontal class="icon" aria-hidden="true" />
          <span class="event__text">{{ commitText(commit) }}</span>
          <time>{{ formatShortTime(commit.at, now) }}</time>
        </div>
      </template>
    </template>
  </PaneBlock>
</template>

<style scoped>
.timeline__more {
  margin-bottom: 4px;
  padding-left: 30px;
}

.event {
  display: grid;
  grid-template-columns: 20px minmax(0, 1fr) auto;
  gap: 10px;
  align-items: center;
  width: 100%;
  min-height: 28px;
  padding: 0;
  border: 0;
  background: none;
  font: inherit;
  font-size: var(--fs-12);
  font-variant-numeric: tabular-nums;
  color: var(--text-mute);
  text-align: left;
}

.event--toggle {
  cursor: pointer;
}

.event--toggle:hover .event__text {
  color: var(--text);
}

.event b {
  color: var(--text);
  font-weight: 500;
}

.event__text {
  min-width: 0;
  overflow-wrap: anywhere;
}

.event__text--fold {
  display: flex;
  align-items: center;
  gap: 4px;
}

.event__label {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.event time {
  font-family: var(--font-sans);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
  white-space: nowrap;
}

.event .icon {
  color: var(--text-faint);
  width: 14px;
  height: 14px;
  justify-self: center;
}

.event--commit .event__text {
  color: var(--text-mute);
}

.c-open {
  color: var(--text-mute);
}

.c-approved {
  color: var(--success);
}

.c-changes {
  color: var(--danger);
}

.c-draft {
  color: var(--text-faint);
}

.c-queued {
  color: var(--warning);
}

.c-merged {
  color: var(--merged);
}
</style>
