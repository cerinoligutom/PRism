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
import { isConversationKind } from "@/lib/asks";
import {
  formatExactTime,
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

const firstLabel = computed<Label | null>(() => props.row.labels[0] ?? null);
const secondLabel = computed<Label | null>(() => props.row.labels[1] ?? null);
const wideMoreCount = computed(() => Math.max(0, props.row.labels.length - 2));
const narrowMoreCount = computed(() => Math.max(0, props.row.labels.length - 1));
const wideMoreText = computed(() =>
  props.row.labels.slice(2).map((label) => label.name).join(", "),
);
const narrowMoreText = computed(() =>
  props.row.labels.slice(1).map((label) => label.name).join(", "),
);

const firstConversationAsk = computed(
  () => props.row.asks.find((ask) => isConversationKind(ask.kind))?.key ?? "",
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
    :data-row-unravel="actionsUnravel"
    :data-row-done-ask="firstConversationAsk"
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
        <span v-if="firstLabel !== null" class="row__labels">
          <span class="label" :style="labelStyle(firstLabel)">{{ firstLabel.name }}</span>
          <span
            v-if="secondLabel !== null"
            class="label row__label--second"
            :style="labelStyle(secondLabel)"
          >
            {{ secondLabel.name }}
          </span>
          <template v-if="wideMoreCount > 0">
            <PRismTooltip v-if="active" :text="wideMoreText" :as-child="true">
              <span class="row__more row__more--wide">+{{ wideMoreCount }}</span>
            </PRismTooltip>
            <span v-else class="row__more row__more--wide">+{{ wideMoreCount }}</span>
          </template>
          <template v-if="narrowMoreCount > 0">
            <PRismTooltip v-if="active" :text="narrowMoreText" :as-child="true">
              <span class="row__more row__more--narrow">+{{ narrowMoreCount }}</span>
            </PRismTooltip>
            <span v-else class="row__more row__more--narrow">+{{ narrowMoreCount }}</span>
          </template>
        </span>
      </div>
      <div class="row__meta">
        <b>{{ props.row.owner }}/{{ props.row.repo }}</b>
        <span class="mono">#{{ props.row.number }}</span>
        <span aria-hidden="true">&middot;</span>
        <span class="row__author">{{ authorLogin }}</span>
        <PRismTooltip
          v-if="active"
          :text="formatExactTime(props.row.opened_at)"
          :as-child="true"
        >
          <span class="opened">
            <span aria-hidden="true">&middot;&ensp;</span>opened
            {{ formatRelativeAgo(props.row.opened_at, props.now) }}
          </span>
        </PRismTooltip>
        <span v-else class="opened">
          <span aria-hidden="true">&middot;&ensp;</span>opened
          {{ formatRelativeAgo(props.row.opened_at, props.now) }}
        </span>
        <span class="row__size mono">
          <span aria-hidden="true">&middot;&ensp;</span>
          <span class="add">+{{ props.row.additions }}</span>{{ " " }}<span class="del">-{{ props.row.deletions }}</span>
        </span>
        <span class="compact-stats">
          <ThreadStat :threads="props.row.threads" :active="active" mini />
          <ReviewersStat :reviewers="props.row.reviewers" :active="active" />
          <ChecksStat :checks="props.row.checks" :active="active" />
        </span>
      </div>
    </div>

    <div class="row__stats">
      <span><ThreadStat :threads="props.row.threads" :active="active" /></span>
      <span><ReviewersStat :reviewers="props.row.reviewers" :active="active" /></span>
      <span><ChecksStat :checks="props.row.checks" :active="active" /></span>
      <span class="status">
        <span :class="statusToneClass">{{ status.label }}</span>
        <PRismTooltip v-if="active" :text="statusTimeTooltip" :as-child="true">
          <span class="status__time">{{ statusTimeText }}</span>
        </PRismTooltip>
        <span v-else class="status__time">{{ statusTimeText }}</span>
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
  display: inline-flex;
  align-items: center;
  gap: 8px;
  flex: 0 1000 auto;
  min-width: 0;
  max-width: 45%;
  overflow: hidden;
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

.row__asks--compact {
  flex-direction: row;
  align-items: center;
  gap: 2px;
}

.row__labels .label {
  flex: 0 1 auto;
  min-width: 0;
  max-width: 140px;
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

.row__more {
  flex: none;
  display: inline-flex;
  align-items: center;
  height: 17px;
  padding: 0 7px;
  border-radius: var(--r-pill);
  background: var(--bg-4);
  color: var(--text-mute);
  font-size: var(--fs-10);
  font-weight: 500;
  white-space: nowrap;
}

.row__more--narrow {
  display: none;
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

  .row__labels .row__label--second {
    display: none;
  }

  .row__labels .row__more--wide {
    display: none;
  }

  .row__labels .row__more--narrow {
    display: inline-flex;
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

:root[data-density="compact"] .row__labels .row__label--second {
  display: none;
}

:root[data-density="compact"] .row__labels .row__more--wide {
  display: none;
}

:root[data-density="compact"] .row__labels .row__more--narrow {
  display: inline-flex;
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
