<script setup lang="ts">
import { computed, type Component } from "vue";
import { GitMerge, GitPullRequest, GitPullRequestClosed, GitPullRequestDraft } from "@lucide/vue";

import type { Label, Row, Status } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import { formatShortTime, statusInfo } from "@/lib/format";

const props = defineProps<{
  row: Row;
  now: number;
}>();

const STATUS_ICONS: Record<Status, Component> = {
  draft: GitPullRequestDraft,
  in_review: GitPullRequest,
  changes_requested: GitPullRequest,
  approved: GitPullRequest,
  queued: GitMerge,
  merged: GitMerge,
  closed: GitPullRequestClosed,
};

const author = computed<string>(() => props.row.author?.login ?? "unknown");
const statusIcon = computed<Component>(() => STATUS_ICONS[props.row.status]);
const statusTime = computed<string>(() => {
  const short = formatShortTime(props.row.status_since, props.now);
  return short === "now" ? "now" : `${short} ago`;
});

function labelStyle(label: Label): string {
  return `--label: #${label.color}`;
}
</script>

<template>
  <div class="identity">
    <h2 class="detail__title">{{ row.title }}</h2>
    <div class="detail__meta">
      <span class="pill" :class="`pill--${statusInfo(row.status).tone}`">
        <component :is="statusIcon" class="icon icon--xs" aria-hidden="true" />
        {{ statusInfo(row.status).label }} {{ statusTime }}
      </span>
      <span class="detail__author">
        <PRismAvatar
          :login="author"
          :avatar-url="row.author?.avatar_url ?? null"
          size="sm"
          :tooltip="null"
        />
        {{ author }}
      </span>
      <span class="mono detail__branches">
        <span>{{ row.head_branch }}</span>
        <span aria-hidden="true">&rarr;</span>
        <span>{{ row.base_branch }}</span>
      </span>
      <span class="mono">
        <span class="add">+{{ row.additions }}</span>
        <span class="del">-{{ row.deletions }}</span>
      </span>
      <span>{{ row.changed_files }} {{ row.changed_files === 1 ? "file" : "files" }}</span>
      <span
        v-for="label in row.labels"
        :key="label.name"
        class="label"
        :style="labelStyle(label)"
      >
        {{ label.name }}
      </span>
    </div>
  </div>
</template>

<style scoped>
.icon {
  width: 16px;
  height: 16px;
  flex: none;
  stroke: currentColor;
  fill: none;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.icon--xs {
  width: 12px;
  height: 12px;
  stroke-width: 2.5;
}

.detail__title {
  font-size: var(--fs-20);
  line-height: 1.3;
  font-weight: 600;
  color: var(--text-strong);
  text-wrap: pretty;
  overflow-wrap: anywhere;
}

.detail__meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px 10px;
  margin-top: 9px;
  font-size: var(--fs-12);
  color: var(--text-mute);
}

.detail__author {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-width: 0;
}

.detail__branches {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-width: 0;
  overflow-wrap: anywhere;
}

.pill {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  height: 22px;
  padding: 0 9px 0 7px;
  border-radius: var(--r-pill);
  font-size: var(--fs-11);
  font-weight: 600;
  white-space: nowrap;
}

.pill--open {
  background: var(--info-bg);
  color: var(--info);
}

.pill--changes {
  background: var(--danger-bg);
  color: var(--danger);
}

.pill--approved {
  background: var(--success-bg);
  color: var(--success);
}

.pill--queued {
  background: var(--warning-bg);
  color: var(--warning);
}

.pill--merged {
  background: var(--merged-bg);
  color: var(--merged);
}

.pill--draft,
.pill--closed {
  background: var(--bg-4);
  color: var(--text-mute);
}

.mono {
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
}

.add {
  color: var(--success);
}

.del {
  color: var(--danger);
}

.label {
  flex: none;
  display: inline-flex;
  align-items: center;
  height: 17px;
  padding: 0 7px;
  border-radius: var(--r-pill);
  font-size: var(--fs-10);
  font-weight: 500;
  color: color-mix(in oklab, var(--label), var(--text-strong) 45%);
  background: color-mix(in oklab, var(--label) 16%, transparent);
}
</style>
