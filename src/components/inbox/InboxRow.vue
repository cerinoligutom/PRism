<script setup lang="ts">
import { computed, ref, type Component } from "vue";
import {
  GitMerge,
  GitPullRequest,
  GitPullRequestClosed,
  GitPullRequestDraft,
} from "@lucide/vue";

import type { Label, PullRequestKey, Row } from "@/api/types";
import ChecksStat from "@/components/inbox/ChecksStat.vue";
import InboxAsk from "@/components/inbox/InboxAsk.vue";
import InboxRowActions from "@/components/inbox/InboxRowActions.vue";
import InboxWaiting from "@/components/inbox/InboxWaiting.vue";
import ReviewersStat from "@/components/inbox/ReviewersStat.vue";
import ThreadStat from "@/components/inbox/ThreadStat.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import {
  formatExactTime,
  formatNumber,
  formatRelativeAgo,
  formatShortTime,
  statusInfo,
} from "@/lib/format";
import { keyText } from "@/lib/keys";
import { unravelUrl } from "@/lib/links";

const props = withDefaults(
  defineProps<{
    row: Row;
    now: number;
    open: boolean;
    compact: boolean;
    archived?: boolean;
  }>(),
  { archived: false },
);

const emit = defineEmits<{
  open: [key: PullRequestKey];
  "open-ask": [key: PullRequestKey, askKey: string];
  "open-url": [url: string];
  archive: [key: PullRequestKey];
  "take-out": [key: PullRequestKey];
}>();

const actionsUnravel = computed(() => unravelUrl(props.row));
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

const shownAsks = computed(() => props.row.asks.slice(0, props.compact ? 1 : 2));
const moreCount = computed(() => Math.max(0, props.row.asks.length - shownAsks.value.length));
const hasCompactStats = computed(
  () =>
    props.row.threads.needs_you + props.row.threads.open > 0 ||
    props.row.reviewers.length > 0 ||
    props.row.checks.state !== "none",
);

const titleLabel = computed(() =>
  props.row.is_new ? `${props.row.title}, new` : props.row.title,
);

const statusTimeText = computed<string>(() => {
  if (props.archived) {
    return `archived ${formatRelativeAgo(props.row.archived_at, props.now)}`;
  }
  return `for ${formatShortTime(props.row.status_since, props.now)}`;
});

const statusTimeTooltip = computed<string>(() => {
  const at = props.archived
    ? (props.row.archived_at ?? props.row.updated_at)
    : props.row.status_since;
  return formatExactTime(at);
});

function labelStyle(label: Label): string {
  return `--label: #${label.color}`;
}

function onRowClick(event: MouseEvent): void {
  if (event.metaKey || event.ctrlKey) {
    event.preventDefault();
    emit("open-url", props.row.url);
    return;
  }
  emit("open", props.row.key);
}

function onRowAuxClick(event: MouseEvent): void {
  event.preventDefault();
  emit("open-url", props.row.url);
}

function onAskOpen(askKey: string): void {
  emit("open-ask", props.row.key, askKey);
}

function onOpenUrl(url: string): void {
  emit("open-url", url);
}

function onMoreClick(event: MouseEvent): void {
  event.stopPropagation();
  if (event.metaKey || event.ctrlKey) {
    event.preventDefault();
    emit("open-url", props.row.url);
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
        <span v-if="props.row.labels.length > 0" class="row__labels">
          <span class="row__labels__guard" aria-hidden="true"></span>
          <span
            v-for="(label, index) in props.row.labels"
            :key="`${label.name}:${index}`"
            class="label"
            :style="labelStyle(label)"
          >
            {{ label.name }}
          </span>
        </span>
      </div>
      <div class="row__meta">
        <span class="row__meta__parts">
          <span class="row__meta__part row__meta__repo">
            <b>{{ props.row.owner }}/{{ props.row.repo }}</b>
            <span class="mono">#{{ props.row.number }}</span>
          </span>
          <span class="row__meta__part row__meta__author">
            <span aria-hidden="true">&middot;&ensp;</span>{{ authorLogin }}
          </span>
          <span class="row__meta__part row__meta__opened">
            <PRismTooltip
              :text="formatExactTime(props.row.opened_at)"
              :disabled="!active"
              :as-child="true"
            >
              <span class="opened">
                <span aria-hidden="true">&middot;&ensp;</span>opened
                {{ formatRelativeAgo(props.row.opened_at, props.now) }}
              </span>
            </PRismTooltip>
          </span>
          <span class="row__meta__part row__meta__size mono">
            <span aria-hidden="true">&middot;&ensp;</span>
            <span class="add">+{{ formatNumber(props.row.additions) }}</span>{{ " " }}<span class="del">-{{ formatNumber(props.row.deletions) }}</span>
          </span>
        </span>
        <span v-if="hasCompactStats" class="compact-stats">
          <ThreadStat :threads="props.row.threads" :active="active" mini />
          <ReviewersStat :reviewers="props.row.reviewers" :active="active" hide-empty />
          <ChecksStat :checks="props.row.checks" :active="active" hide-empty />
        </span>
      </div>
    </div>

    <div class="row__stats">
      <span><ThreadStat :threads="props.row.threads" :active="active" /></span>
      <span><ReviewersStat :reviewers="props.row.reviewers" :active="active" /></span>
      <span><ChecksStat :checks="props.row.checks" :active="active" /></span>
      <span class="status">
        <span :class="statusToneClass">{{ status.label }}</span>
        <PRismTooltip :text="statusTimeTooltip" :disabled="!active" :as-child="true">
          <span class="status__time">{{ statusTimeText }}</span>
        </PRismTooltip>
      </span>
    </div>

    <div
      v-if="!props.archived && (shownAsks.length > 0 || props.row.waiting.length > 0 || props.row.section === 'waiting')"
      class="row__asks"
      :class="{ 'row__asks--compact': props.compact }"
    >
      <InboxAsk
        v-for="ask in shownAsks"
        :key="ask.key"
        :ask="ask"
        :base-branch="props.row.base_branch"
        :now="props.now"
        :active="active"
        @open="onAskOpen"
        @open-url="onOpenUrl"
      />
      <button
        v-if="moreCount > 0 && props.compact"
        type="button"
        class="ask__more-inline"
        @click="onMoreClick"
        @auxclick.middle.stop.prevent="onOpenUrl(props.row.url)"
      >
        {{ moreCount }} more
      </button>
      <button
        v-if="moreCount > 0 && !props.compact"
        type="button"
        class="ask ask__more"
        @click="onMoreClick"
        @auxclick.middle.stop.prevent="onOpenUrl(props.row.url)"
      >
        {{ moreCount }} more
      </button>
      <InboxWaiting v-if="props.row.asks.length === 0" :row="props.row" :now="props.now" />
    </div>

    <InboxRowActions
      v-if="active"
      :row-key="props.row.key"
      :url="props.row.url"
      :unravel="actionsUnravel"
      :archived="props.archived"
      @open-url="onOpenUrl"
      @archive="emit('archive', $event)"
      @take-out="emit('take-out', $event)"
    />
  </article>
</template>

<style scoped>
.row {
  position: relative;
  display: grid;
  grid-template-columns: 8px 16px minmax(0, 1fr) auto;
  column-gap: 10px;
  padding: 9px 16px 10px 12px;
  border-bottom: 1px solid var(--border-1);
  content-visibility: auto;
  contain-intrinsic-size: auto 84px;
  cursor: default;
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
  flex: 0 1 auto;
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

.row__labels {
  display: flex;
  flex-wrap: wrap;
  align-content: flex-start;
  /* From zero, so that the title never gives up a fraction of a pixel to them. */
  flex: 1 1 0;
  min-width: 0;
  max-height: 17px;
  overflow: hidden;
  align-self: center;
}

.row__labels__guard {
  flex: 0 0 0;
  width: 0;
  height: 17px;
}

.row__meta {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 1px;
  min-width: 0;
  font-size: var(--fs-11);
  color: var(--text-faint);
  white-space: nowrap;
  overflow: hidden;
}

.row__meta__parts {
  display: flex;
  flex-wrap: wrap;
  align-content: flex-start;
  align-items: center;
  gap: 0 6px;
  flex: 1 1 auto;
  min-width: 0;
  height: 16px;
  line-height: 16px;
  overflow: hidden;
}

.row__meta__part {
  flex: none;
  white-space: nowrap;
}

.row__meta__repo {
  flex: 0 0 auto;
  display: inline-flex;
  align-items: baseline;
  gap: 6px;
  max-width: 100%;
  min-width: 0;
  overflow: hidden;
}

.row__meta__repo b {
  flex: 0 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-weight: 500;
  color: var(--text-mute);
}

.row__meta__repo .mono {
  flex: none;
}

.row__meta .mono {
  font-size: var(--fs-10);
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

.row__asks--compact {
  flex-direction: row;
  align-items: center;
  gap: 2px;
}

.row__labels .label {
  flex: none;
  max-width: 160px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  display: inline-block;
  height: 17px;
  line-height: 17px;
  padding: 0 7px;
  border-radius: var(--r-pill);
  font-size: var(--fs-10);
  font-weight: 500;
  color: color-mix(in oklab, var(--label), var(--text-strong) 45%);
  background: color-mix(in oklab, var(--label) 16%, transparent);
}

.row__labels .label + .label {
  margin-left: 8px;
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

.ask__more-inline {
  flex: none;
  height: 22px;
  padding: 0 6px;
  border: 0;
  border-radius: var(--r-2);
  background: none;
  font-family: var(--font-sans);
  font-size: var(--fs-11);
  color: var(--text-faint);
  white-space: nowrap;
  cursor: pointer;
}

.ask__more-inline:hover {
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
    flex: none;
    height: 16px;
  }

  .compact-stats :deep(.checks),
  .compact-stats :deep(.threads-mini) {
    font-family: var(--font-mono);
    font-size: var(--fs-10);
    line-height: 16px;
  }

  .compact-stats :deep(.reviewers__more) {
    line-height: 16px;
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

:root[data-density="compact"] .row__meta__opened,
:root[data-density="compact"] .row__meta__size {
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
