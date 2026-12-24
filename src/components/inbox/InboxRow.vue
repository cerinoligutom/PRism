<script setup lang="ts">
import { computed, ref, type Component } from "vue";
import {
  Archive,
  ExternalLink,
  GitMerge,
  GitPullRequest,
  GitPullRequestClosed,
  GitPullRequestDraft,
} from "@lucide/vue";

import type { Label, PullRequestKey, Row } from "@/api/types";
import ChecksStat from "@/components/inbox/ChecksStat.vue";
import InboxAsk from "@/components/inbox/InboxAsk.vue";
import InboxWaiting from "@/components/inbox/InboxWaiting.vue";
import ReviewersStat from "@/components/inbox/ReviewersStat.vue";
import ThreadStat from "@/components/inbox/ThreadStat.vue";
import { formatRelativeAgo, formatShortTime, statusInfo } from "@/lib/format";
import { keyText } from "@/lib/keys";

const props = defineProps<{
  row: Row;
  now: number;
  open: boolean;
  compact: boolean;
}>();

const emit = defineEmits<{
  open: [key: PullRequestKey];
  "open-ask": [key: PullRequestKey, askKey: string];
  "open-github": [url: string];
  archive: [key: PullRequestKey];
}>();

const hovered = ref(false);
const focused = ref(false);
const active = computed(() => hovered.value || focused.value);

const status = computed(() => statusInfo(props.row.status));
const statusToneClass = computed(() => `c-${status.value.tone}`);
const authorLogin = computed(() => props.row.author?.login ?? "A deleted account");

const stateIcon = computed<Component>(() => {
  switch (props.row.status) {
    case "draft":
      return GitPullRequestDraft;
    case "queued":
    case "merged":
      return GitMerge;
    case "closed":
      return GitPullRequestClosed;
    default:
      return GitPullRequest;
  }
});

const shownAsks = computed(() =>
  props.row.asks.slice(0, props.compact ? 1 : 2),
);

const moreCount = computed(() => Math.max(0, props.row.asks.length - shownAsks.value.length));

const titleLabel = computed(() =>
  props.row.is_new ? `${props.row.title}, new` : props.row.title,
);

function labelStyle(label: Label): string {
  return `--label: #${label.color}`;
}

function onRowClick(event: MouseEvent): void {
  if (event.metaKey || event.ctrlKey) {
    event.preventDefault();
    emit("open-github", props.row.url);
    return;
  }
  emit("open", props.row.key);
}

function onRowAuxClick(event: MouseEvent): void {
  event.preventDefault();
  emit("open-github", props.row.url);
}

function onAskOpen(askKey: string): void {
  emit("open-ask", props.row.key, askKey);
}

function onOpenGithub(url: string): void {
  emit("open-github", url);
}

function onMoreClick(event: MouseEvent): void {
  event.stopPropagation();
  if (event.metaKey || event.ctrlKey) {
    event.preventDefault();
    emit("open-github", props.row.url);
    return;
  }
  emit("open", props.row.key);
}

function onFocusOut(event: FocusEvent): void {
  const current = event.currentTarget;
  const next = event.relatedTarget;
  if (current instanceof HTMLElement && next instanceof Node && current.contains(next)) {
    return;
  }
  focused.value = false;
}
</script>

<template>
  <article
    class="row"
    :class="{ 'row--new': props.row.is_new, 'row--open': props.open }"
    :data-row-key="keyText(props.row.key)"
    :data-row-url="props.row.url"
    @mouseenter="hovered = true"
    @mouseleave="hovered = false"
    @focusin="focused = true"
    @focusout="onFocusOut"
    @click="onRowClick"
    @auxclick.middle="onRowAuxClick"
  >
    <span class="row__dot" aria-hidden="true"></span>
    <span
      class="row__state"
      :class="statusToneClass"
      role="img"
      :aria-label="status.label"
    >
      <component :is="stateIcon" class="icon" aria-hidden="true" />
    </span>

    <div class="row__main">
      <div class="row__title">
        <a
          class="row__title-link"
          data-row-title
          :href="props.row.url"
          :aria-label="titleLabel"
          :aria-current="props.open ? 'true' : undefined"
          @click.prevent
        >
          {{ props.row.title }}
        </a>
        <span
          v-for="label in props.row.labels"
          :key="label.name"
          class="label"
          :style="labelStyle(label)"
        >
          {{ label.name }}
        </span>
      </div>
      <div class="row__meta">
        <b>{{ props.row.owner }}/{{ props.row.repo }}</b>
        <span class="mono">#{{ props.row.number }}</span>
        <span aria-hidden="true">&middot;</span>
        <span class="row__author">{{ authorLogin }}</span>
        <span class="opened">
          <span aria-hidden="true">&middot;&ensp;</span>opened
          {{ formatRelativeAgo(props.row.opened_at, props.now) }}
        </span>
        <span class="row__size mono">
          <span aria-hidden="true">&middot;&ensp;</span>
          <span class="add">+{{ props.row.additions }}</span>
          <span class="del">-{{ props.row.deletions }}</span>
        </span>
        <span class="compact-stats">
          <ThreadStat :threads="props.row.threads" mini />
          <ReviewersStat :reviewers="props.row.reviewers" />
          <ChecksStat :checks="props.row.checks" />
        </span>
      </div>
    </div>

    <div class="row__stats">
      <span><ThreadStat :threads="props.row.threads" /></span>
      <span><ReviewersStat :reviewers="props.row.reviewers" /></span>
      <span><ChecksStat :checks="props.row.checks" /></span>
      <span class="status">
        <span :class="statusToneClass">{{ status.label }}</span>
        <span class="status__time">for {{ formatShortTime(props.row.status_since, props.now) }}</span>
      </span>
    </div>

    <div
      v-if="shownAsks.length > 0 || props.row.waiting.length > 0 || props.row.section === 'waiting'"
      class="row__asks"
    >
      <InboxAsk
        v-for="ask in shownAsks"
        :key="ask.key"
        :ask="ask"
        :base-branch="props.row.base_branch"
        :now="props.now"
        :active="active"
        @open="onAskOpen"
        @open-github="onOpenGithub"
      />
      <button
        v-if="moreCount > 0"
        type="button"
        class="ask ask__more"
        @click="onMoreClick"
        @auxclick.middle.stop.prevent="onOpenGithub(props.row.url)"
      >
        {{ moreCount }} more
      </button>
      <InboxWaiting v-if="props.row.asks.length === 0" :row="props.row" :now="props.now" />
    </div>

    <div v-if="active" class="row__actions" @click.stop @auxclick.middle.stop>
      <button
        type="button"
        class="row__action"
        aria-label="Open on GitHub"
        @click="onOpenGithub(props.row.url)"
      >
        <ExternalLink class="icon icon--sm" aria-hidden="true" />
      </button>
      <button
        type="button"
        class="row__action"
        aria-label="Archive"
        @click="emit('archive', props.row.key)"
      >
        <Archive class="icon icon--sm" aria-hidden="true" />
      </button>
    </div>
  </article>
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

.icon--sm {
  width: 14px;
  height: 14px;
}

.row {
  position: relative;
  display: grid;
  grid-template-columns: 8px 16px minmax(0, 1fr) auto;
  column-gap: 10px;
  padding: 9px 16px 10px 12px;
  border-bottom: 1px solid var(--border-1);
  content-visibility: auto;
  contain-intrinsic-size: auto 84px;
}

.row:hover {
  background: var(--bg-2);
}

.row--open,
.row--open:hover {
  background: var(--bg-3);
}

.row--open::before {
  content: "";
  position: absolute;
  inset: 0 auto 0 0;
  width: 2px;
  background: var(--accent);
}

.row__dot {
  width: 7px;
  height: 7px;
  margin-top: 7px;
  border-radius: 50%;
}

.row--new .row__dot {
  background: var(--accent);
}

.row__state {
  margin-top: 2px;
  display: inline-flex;
}

.row__main {
  min-width: 0;
}

.row__title {
  display: flex;
  align-items: baseline;
  gap: 8px;
  min-width: 0;
}

.row__title-link {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: var(--fs-13);
  font-weight: 500;
  color: var(--text-strong);
  text-decoration: none;
}

.row--new .row__title-link {
  font-weight: 600;
}

.row__meta {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 1px;
  min-width: 0;
  font-size: var(--fs-11);
  color: var(--text-faint);
  white-space: nowrap;
  overflow: hidden;
}

.row__meta b {
  font-weight: 500;
  color: var(--text-mute);
}

.row__meta .mono {
  font-size: var(--fs-10);
}

.row__author {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.row__stats {
  display: grid;
  grid-template-columns: var(--stat-columns);
  column-gap: 14px;
  align-items: start;
  padding-top: 3px;
  font-size: var(--fs-11);
  color: var(--text-mute);
}

.row__asks {
  display: flex;
  flex-direction: column;
  margin-top: 5px;
  grid-column: 3 / -1;
  min-width: 0;
}

.row__actions {
  position: absolute;
  top: 7px;
  right: 12px;
  z-index: 1;
  display: flex;
  gap: 2px;
  padding: 2px;
  border-radius: var(--r-2);
  border: 1px solid var(--border-1);
  background: var(--bg-1);
  box-shadow: var(--shadow-1);
}

.row__action {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  padding: 0;
  border: 0;
  border-radius: var(--r-1);
  background: transparent;
  color: var(--text-faint);
  cursor: pointer;
}

.row__action:hover {
  background: var(--bg-3);
  color: var(--text);
}

.row__action:focus-visible {
  outline: 2px solid var(--focus-ring);
  outline-offset: 1px;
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

.ask__more {
  display: flex;
  align-items: center;
  height: 21px;
  margin-left: -6px;
  padding: 0 6px 0 23px;
  border: 0;
  border-radius: var(--r-2);
  background: none;
  font-family: var(--font-sans);
  font-size: var(--fs-11);
  color: var(--text-faint);
  text-align: left;
  cursor: pointer;
}

.ask__more:hover {
  background: var(--bg-4);
}

.status {
  display: flex;
  flex-direction: column;
  line-height: 1.35;
  white-space: nowrap;
}

.status__time {
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  color: var(--text-faint);
}

.c-open {
  color: var(--info);
}

.c-draft,
.c-closed {
  color: var(--text-faint);
}

.c-approved {
  color: var(--success);
}

.c-changes {
  color: var(--danger);
}

.c-queued {
  color: var(--warning);
}

.c-merged {
  color: var(--merged);
}

.add {
  color: var(--success);
}

.del {
  color: var(--danger);
}

.compact-stats {
  display: none;
}

.row:hover :deep(.reviewer .avatar) {
  border-color: var(--bg-2);
}

.row--open :deep(.reviewer .avatar) {
  border-color: var(--bg-3);
}

@container list (width < 780px) {
  .row {
    grid-template-columns: 8px 16px minmax(0, 1fr);
  }

  .row__stats {
    display: none;
  }

  .compact-stats {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    margin-left: auto;
    padding-left: 10px;
    flex: none;
  }

  .compact-stats :deep(.checks),
  .compact-stats :deep(.threads-mini) {
    font-family: var(--font-mono);
    font-size: var(--fs-10);
  }

  .compact-stats :deep(.reviewer .avatar) {
    width: 16px;
    height: 16px;
    font-size: 7px;
  }

  .compact-stats :deep(.reviewer + .reviewer) {
    margin-left: 2px;
  }

  .compact-stats :deep(.reviewer__state) {
    width: 7px;
    height: 7px;
    right: -2px;
    bottom: -2px;
  }

  .compact-stats :deep(.reviewer__state svg) {
    display: none;
  }

  .row__size {
    display: none;
  }
}

:root[data-density="compact"] .row {
  padding-block: 5px 6px;
}

:root[data-density="compact"] .row__main {
  display: flex;
  align-items: baseline;
  gap: 10px;
}

:root[data-density="compact"] .row__title {
  flex: 0 1 auto;
}

:root[data-density="compact"] .row__title-link {
  font-size: var(--fs-12);
}

:root[data-density="compact"] .row__meta {
  flex: 1 1 200px;
  min-width: 120px;
}

:root[data-density="compact"] .opened,
:root[data-density="compact"] .row__size {
  display: none;
}

:root[data-density="compact"] .row__asks {
  margin-top: 0;
}

:root[data-density="compact"] .status {
  flex-direction: row;
  gap: 6px;
  align-items: baseline;
}
</style>
