<script setup lang="ts">
import {
  computed,
  ref,
  watch,
  type Component,
  type ComponentPublicInstance,
} from "vue";
import { Check, MessageSquare, RotateCcw, X } from "@lucide/vue";

import { backend } from "@/api";
import type { PullRequestKey, WorkItem, WorkStats } from "@/api/types";
import PRismLines from "@/components/ui/PRismLines.vue";
import PRismSegmented, {
  type SegmentedOption,
} from "@/components/ui/PRismSegmented.vue";
import PRismState from "@/components/ui/PRismState.vue";
import PRismTitle from "@/components/ui/PRismTitle.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { useNowSeconds } from "@/composables/useNowSeconds";
import { useOpenLink } from "@/composables/useOpenLink";
import {
  useOpenPullRequest,
  type OpenPullRequestState,
} from "@/composables/useOpenPullRequest";
import {
  durationText,
  formatExactTime,
  formatNumber,
  formatRelativeAgo,
} from "@/lib/format";
import { DELETED_ACCOUNT } from "@/lib/names";
import type { StateKind } from "@/lib/signals";
import { stateTip } from "@/lib/tips";
import type { Tone } from "@/lib/tones";
import type { WorkRange } from "@/lib/workSpan";

type ListKind = "merged" | "reviewed";

interface VerdictInfo {
  readonly icon: Component | null;
  readonly tone: Tone | null;
  readonly word: string;
  readonly tooltip: string;
}

const props = defineProps<{
  stats: WorkStats;
  range: WorkRange;
}>();

const kind = ref<ListKind>("merged");
const limit = ref(20);
const now = useNowSeconds();
const { current, open } = useOpenPullRequest();
const { openLink } = useOpenLink();
const rowElements = new Map<string, HTMLElement>();

const options = computed<readonly SegmentedOption[]>(() => [
  { value: "merged", label: `Merged ${formatNumber(props.stats.now.merged)}` },
  { value: "reviewed", label: `Reviewed ${formatNumber(props.stats.now.reviewed)}` },
]);

const items = computed<readonly WorkItem[]>(() =>
  kind.value === "merged" ? props.stats.merged : props.stats.reviewed,
);

function stateKind(item: WorkItem): StateKind {
  if (item.state === "open" && item.is_draft) return "draft";
  return item.state;
}

function verdictFor(item: WorkItem): VerdictInfo {
  if (kind.value === "merged") {
    if (item.verdict === "approved") {
      return {
        icon: Check,
        tone: "go",
        word: "First try",
        tooltip: "Reviewed, and nobody requested changes",
      };
    }
    if (item.verdict === null) {
      return {
        icon: null,
        tone: null,
        word: "Not reviewed",
        tooltip: "Merged without a review by someone else",
      };
    }
    return {
      icon: RotateCcw,
      tone: "stop",
      word: "After changes",
      tooltip: "Someone requested changes before it was merged",
    };
  }
  if (item.verdict === "approved") {
    return { icon: Check, tone: "go", word: "Approved", tooltip: "You approved it" };
  }
  if (item.verdict === "changes_requested") {
    return {
      icon: X,
      tone: "stop",
      word: "Changes requested",
      tooltip: "You requested changes",
    };
  }
  if (
    item.verdict === "commented" ||
    item.verdict === "dismissed" ||
    item.verdict === "unsubmitted"
  ) {
    return {
      icon: MessageSquare,
      tone: "review",
      word: "Commented",
      tooltip: "You commented without approving or requesting changes",
    };
  }
  return {
    icon: null,
    tone: null,
    word: "Not reviewed",
    tooltip: "No verdict recorded",
  };
}

const rows = computed(() =>
  items.value.map((item) => ({ item, verdict: verdictFor(item) })),
);
const visibleRows = computed(() => rows.value.slice(0, limit.value));
const showMoreLabel = computed(
  () => `Show ${Math.min(20, rows.value.length - limit.value)} more`,
);

const kindHead = computed(() => (kind.value === "merged" ? "Review" : "Your verdict"));
const durationHead = computed(() =>
  kind.value === "merged" ? "Time to merge" : "You took",
);
const whenHead = computed(() => (kind.value === "merged" ? "Merged" : "Reviewed"));

watch([() => props.range, kind], () => {
  limit.value = 20;
});

function onKind(value: string): void {
  if (value === "merged" || value === "reviewed") kind.value = value;
}

function showMore(): void {
  limit.value += 20;
}

function authorOf(item: WorkItem): string {
  return item.author?.login ?? DELETED_ACCOUNT;
}

function rememberRow(
  id: string,
  element: Element | ComponentPublicInstance | null,
): void {
  if (element instanceof HTMLElement) rowElements.set(id, element);
  else rowElements.delete(id);
}

async function onClick(item: WorkItem, event: MouseEvent): Promise<void> {
  event.preventDefault();
  if (event.metaKey || event.ctrlKey || event.button === 1) {
    void openLink(item.url);
    return;
  }
  let key: PullRequestKey | null = null;
  try {
    key = await backend.findPullRequest(item.owner, item.repo, item.number);
  } catch {
    key = null;
  }
  if (key === null) {
    void openLink(item.url);
    return;
  }
  await open(key);
}

function onAuxClick(item: WorkItem, event: MouseEvent): void {
  if (event.button !== 1) return;
  event.preventDefault();
  void openLink(item.url);
}

function rowOf(state: OpenPullRequestState | null | undefined): HTMLElement | undefined {
  return state ? rowElements.get(state.key.id) : undefined;
}

/** Where the row is in the window, or null when it's out of view. */
function placeInView(row: HTMLElement): number | null {
  const view = row.closest(".scroll")?.getBoundingClientRect();
  const { top, bottom } = row.getBoundingClientRect();
  return view !== undefined && bottom > view.top && top < view.bottom ? top : null;
}

let placeBefore: number | null = null;

watch(
  current,
  (next, previous) => {
    const row = rowOf(next ?? previous);
    placeBefore = row === undefined ? null : placeInView(row);
  },
  { flush: "sync" },
);

/** Beside the pull request the page is narrower, which moves everything below the charts. */
function keepPlace(row: HTMLElement): void {
  const scroller = row.closest(".scroll");
  const isShown = row.getClientRects().length > 0;
  if (placeBefore === null || scroller === null || !isShown) return;
  scroller.scrollTop += row.getBoundingClientRect().top - placeBefore;
}

watch(
  current,
  (next, previous) => {
    const row = rowOf(next ?? previous);
    if (row === undefined) return;
    keepPlace(row);
    if (next !== null) return;
    const active = document.activeElement;
    if (active === null || active === document.body || !active.isConnected) row.focus();
  },
  { flush: "post" },
);
</script>

<template>
  <section class="work-list">
    <div class="work-list__bar">
      <h2 class="work-list__heading">Pull requests</h2>
      <PRismSegmented
        :model-value="kind"
        :options="options"
        size="sm"
        aria-label="Pull request kind"
        @update:model-value="onKind"
      />
    </div>

    <div class="work-list__panel">
      <div class="work-list__cols work-list__heads">
        <span aria-hidden="true"></span>
        <span class="work-list__name-head">Pull request</span>
        <span class="work-list__verdict-head">{{ kindHead }}</span>
        <span class="work-list__cell--right work-list__lines">Lines</span>
        <span class="work-list__cell--right work-list__duration">{{ durationHead }}</span>
        <span class="work-list__cell--right">{{ whenHead }}</span>
      </div>

      <div class="work-list__rows">
        <a
          v-for="row in visibleRows"
          :key="row.item.url"
          :ref="(el) => rememberRow(row.item.id, el)"
          class="work-list__cols work-list__row"
          :class="{ 'work-list__row--open': row.item.id === current?.key.id }"
          :href="row.item.url"
          :aria-current="row.item.id === current?.key.id ? 'true' : undefined"
          @click="onClick(row.item, $event)"
          @auxclick="onAuxClick(row.item, $event)"
        >
          <PRismTooltip v-bind="stateTip(stateKind(row.item))" side="left" :as-child="true">
            <PRismState :kind="stateKind(row.item)" />
          </PRismTooltip>
          <span class="work-list__title">
            <span class="work-list__name"><PRismTitle :title="row.item.title" /></span>
            <span class="work-list__where">
              <span class="work-list__ref">
                <span class="work-list__owner">{{ row.item.owner }}/</span>{{ row.item.repo }} #{{ row.item.number }}
              </span>
              <span v-if="kind === 'reviewed'" class="work-list__author">
                {{ authorOf(row.item) }}
              </span>
            </span>
          </span>
          <span
            class="work-list__verdict"
            :class="[
              row.verdict.tone === null ? 'work-list__verdict--plain' : `tone--${row.verdict.tone}`,
            ]"
          >
            <PRismTooltip :text="row.verdict.tooltip" :as-child="true">
              <span class="work-list__verdict-inner">
                <component
                  :is="row.verdict.icon"
                  v-if="row.verdict.icon !== null"
                  class="work-list__verdict-icon"
                  aria-hidden="true"
                />
                <span class="work-list__verdict-word">{{ row.verdict.word }}</span>
              </span>
            </PRismTooltip>
          </span>
          <span class="work-list__cell--right work-list__lines work-list__muted">
            <PRismLines :added="row.item.additions" :removed="row.item.deletions" :active="true" />
          </span>
          <span class="work-list__cell--right work-list__duration work-list__muted">
            {{ row.item.seconds === null ? "" : durationText(row.item.seconds) }}
          </span>
          <span class="work-list__cell--right work-list__when work-list__muted">
            <PRismTooltip :text="formatExactTime(row.item.at)" :as-child="true">
              <span>{{ formatRelativeAgo(row.item.at, now) }}</span>
            </PRismTooltip>
          </span>
        </a>
      </div>

      <div v-if="rows.length > limit" class="work-list__footer">
        <button type="button" class="text-button" @click="showMore">
          {{ showMoreLabel }}
        </button>
      </div>
    </div>
  </section>
</template>

<style scoped>
.work-list {
  min-width: 0;
  margin-top: 20px;
}

.work-list__bar {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 8px;
  min-width: 0;
}

.work-list__heading {
  margin: 0;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
}

.work-list__panel {
  min-width: 0;
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  background: var(--bg-2);
  --surface: var(--bg-2);
}

.work-list__cols {
  display: grid;
  grid-template-columns: 16px minmax(0, 1fr) 128px 104px 84px 76px;
  column-gap: 12px;
  align-items: center;
  padding: 0 14px;
  min-width: 0;
}

.work-list__heads {
  height: 26px;
  font-size: var(--fs-10);
  font-weight: 500;
  color: var(--text-faint);
  border-bottom: 1px solid var(--border-1);
  white-space: nowrap;
}

.work-list__cell--right {
  text-align: right;
}

.work-list__lines {
  display: flex;
  justify-content: flex-end;
  min-width: 0;
}

.work-list__row {
  position: relative;
  height: 36px;
  border-bottom: 1px solid var(--border-1);
  color: var(--text);
  font-size: var(--fs-12);
  text-decoration: none;
}

.work-list__rows .work-list__row:last-child {
  border-bottom: 0;
}

.work-list__row:hover {
  background: color-mix(in oklab, var(--text) 4%, transparent);
}

.work-list__row--open,
.work-list__row--open:hover {
  background: var(--bg-3);
}

.work-list__row--open::before {
  content: "";
  position: absolute;
  inset: 0 auto 0 0;
  width: 2px;
  background: var(--accent);
}

.work-list__title {
  display: flex;
  align-items: baseline;
  gap: 8px;
  min-width: 0;
}

.work-list__name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-weight: 500;
  color: var(--text-strong);
}

.work-list__where {
  display: flex;
  flex: none;
  gap: 8px;
  min-width: 0;
}

.work-list__ref,
.work-list__author {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: var(--fs-11);
  color: var(--text-faint);
}

.work-list__verdict {
  display: flex;
  align-items: center;
  min-width: 0;
  font-size: var(--fs-11);
}

.work-list__verdict-inner {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-width: 0;
  max-width: 100%;
  font-size: var(--fs-11);
  color: var(--text-mute);
  white-space: nowrap;
}

.work-list__verdict-word {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.work-list__verdict--plain .work-list__verdict-inner {
  color: var(--text-faint);
}

.work-list__verdict-icon {
  flex: none;
  width: 13px;
  height: 13px;
  stroke-width: 2.75;
  color: var(--tone, var(--text-faint));
}

.work-list__muted {
  color: var(--text-mute);
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.work-list__when span {
  font-variant-numeric: tabular-nums;
}

.work-list__footer {
  padding: 8px 14px 10px;
  border-top: 1px solid var(--border-1);
}

/* Two lines, as in the inbox: the title keeps its room, and everything about it stands below. */
@container stats (width < 860px) {
  .work-list__cols {
    grid-template-columns: 16px minmax(0, max-content) minmax(0, 1fr) 104px 84px 76px;
  }

  .work-list__row {
    row-gap: 2px;
    align-content: center;
    height: 50px;
  }

  .work-list__title {
    display: contents;
  }

  .work-list__name,
  .work-list__name-head {
    grid-column: 2 / 4;
  }

  .work-list__where {
    grid-area: 2 / 2;
  }

  .work-list__verdict {
    grid-area: 2 / 3 / auto / -1;
  }

  .work-list__verdict-head {
    display: none;
  }
}

@container stats (width < 700px) {
  .work-list__cols {
    grid-template-columns: 16px minmax(0, max-content) minmax(0, 1fr) 84px 76px;
  }

  .work-list__lines {
    display: none;
  }
}

@container stats (width < 480px) {
  .work-list__cols {
    grid-template-columns: 16px minmax(0, max-content) minmax(0, 1fr) 76px;
  }

  .work-list__duration,
  .work-list__owner {
    display: none;
  }
}
</style>
