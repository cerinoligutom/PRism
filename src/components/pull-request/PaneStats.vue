<script setup lang="ts">
import { computed, type Component } from "vue";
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
  X,
} from "@lucide/vue";

import type { Row, Stats } from "@/api/types";
import AskText from "@/components/ui/AskText.vue";
import PRismCount from "@/components/ui/PRismCount.vue";
import PRismMeter from "@/components/ui/PRismMeter.vue";
import PRismStat from "@/components/ui/PRismStat.vue";
import PRismTipText from "@/components/ui/PRismTipText.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import ReviewersSignal from "@/components/signals/ReviewersSignal.vue";
import ReviewersTip from "@/components/signals/ReviewersTip.vue";
import ThreadsTip from "@/components/signals/ThreadsTip.vue";
import { formatNumber } from "@/lib/format";
import {
  pullRequestStats,
  reviewVerdicts,
  type PaneStat,
  type PaneStatId,
  type ReviewVerdicts,
} from "@/lib/pullRequestStats";
import {
  approvalsCount,
  checkParts,
  checksCount,
  checksLabel,
  checksStarting,
  checksWords,
  reviewsWords,
  threadParts,
  threadsCount,
  threadsLabel,
} from "@/lib/signals";
import StatPlaceholder from "./StatPlaceholder.vue";

const props = defineProps<{
  row: Row;
  stats: Stats | null;
  now: number;
}>();

interface ThreadKey {
  readonly kind: "you" | "open" | "resolved";
  readonly count: number;
  readonly words: string;
  readonly tall: boolean;
  readonly color: string;
}

interface StatGroup {
  readonly id: "times" | "counts";
  readonly stats: readonly PaneStat[];
  readonly placeholders: number;
}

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

const threads = computed(() => props.row.threads);
const threadsTotal = computed(
  () => props.row.threads.needs_you + props.row.threads.open + props.row.threads.resolved,
);
const threadCount = computed(() => threadsCount(props.row.threads));
const threadKeys = computed<readonly ThreadKey[]>(() => {
  const keys: ThreadKey[] = [];
  const { needs_you: you, open, resolved } = props.row.threads;
  if (you > 0) {
    keys.push({
      kind: "you",
      count: you,
      words: you === 1 ? "needs you" : "need you",
      tall: true,
      color: "var(--accent)",
    });
  }
  if (open > 0) {
    keys.push({ kind: "open", count: open, words: "open", tall: false, color: "var(--thread-open)" });
  }
  if (resolved > 0) {
    keys.push({
      kind: "resolved",
      count: resolved,
      words: "resolved",
      tall: false,
      color: "var(--settled)",
    });
  }
  return keys;
});

const hasReviewers = computed(() => props.row.reviewers.length > 0);
const reviewerCount = computed(() => approvalsCount(props.row.reviewers));
const reviews = computed(() => reviewsWords(props.row.reviewers));

const checks = computed(() => props.row.checks);
const checkCount = computed(() => checksCount(props.row.checks));
const starting = computed(() => checksStarting(props.row));
const checkWords = computed(() => checksWords(props.row.checks, starting.value));

const groups = computed<readonly StatGroup[]>(() => {
  const stats = pullRequestStats(props.row, props.stats, props.now);
  const loading = props.stats === null;
  return [
    { id: "times", stats: stats.times, placeholders: loading ? 3 : 0 },
    { id: "counts", stats: stats.counts, placeholders: loading ? 4 : 0 },
  ];
});
const verdicts = computed<ReviewVerdicts | null>(() =>
  props.stats === null ? null : reviewVerdicts(props.stats),
);

function statIcon(stat: PaneStat): Component {
  if (stat.id === "age") return STATE_ICONS[props.row.state];
  return ICONS[stat.id];
}

function hasVerdicts(value: ReviewVerdicts): boolean {
  return value.approved + value.changesRequested + value.commented > 0;
}
</script>

<template>
  <div class="stats">
    <div class="gates">
      <PRismTooltip v-if="threadsTotal > 0" :as-child="true">
        <div class="gate">
          <span class="gate__head">
            <span>Threads</span>
            <PRismCount v-if="threadCount !== null" :count="threadCount" />
          </span>
          <div class="gate__sign">
            <span class="gate__meter" role="img" :aria-label="threadsLabel(threads)">
              <PRismMeter :parts="threadParts(threads)" size="pane" />
            </span>
          </div>
          <div class="gate__text" aria-hidden="true">
            <span
              v-for="key in threadKeys"
              :key="key.kind"
              class="key"
              :class="{ 'key--tall': key.tall }"
              :style="{ '--key': key.color }"
            >
              <span><b>{{ formatNumber(key.count) }}</b> {{ key.words }}</span>
            </span>
          </div>
        </div>
        <template #content>
          <ThreadsTip :threads="threads" />
        </template>
      </PRismTooltip>
      <div v-else class="gate gate--none">
        <span class="gate__head"><span>Threads</span></span>
        <div class="gate__sign"></div>
        <div class="gate__text"><span>No threads</span></div>
      </div>

      <PRismTooltip v-if="hasReviewers" :as-child="true">
        <div class="gate">
          <span class="gate__head">
            <span>Reviewers</span>
            <PRismCount v-if="reviewerCount !== null" :count="reviewerCount" />
          </span>
          <div class="gate__sign">
            <ReviewersSignal
              :reviewers="row.reviewers"
              :now="now"
              :places="4"
              :counted="false"
            />
          </div>
          <div class="gate__text" aria-hidden="true">
            <AskText :segments="reviews" />
          </div>
        </div>
        <template #content>
          <ReviewersTip :reviewers="row.reviewers" :now="now" />
        </template>
      </PRismTooltip>
      <div v-else class="gate gate--none">
        <span class="gate__head"><span>Reviewers</span></span>
        <div class="gate__sign"></div>
        <div class="gate__text"><span>Nobody was asked</span></div>
      </div>

      <PRismTooltip v-if="checks.state !== 'none'" :as-child="true">
        <div class="gate">
          <span class="gate__head">
            <span>Checks</span>
            <PRismCount v-if="checkCount !== null" :count="checkCount" />
          </span>
          <div class="gate__sign">
            <span class="gate__meter" role="img" :aria-label="checksLabel(checks)">
              <PRismMeter :parts="checkParts(checks)" size="pane" />
            </span>
          </div>
          <div class="gate__text" aria-hidden="true">
            <AskText :segments="checkWords" />
          </div>
        </div>
        <template #content>
          <PRismTipText :text="checksLabel(checks)" />
        </template>
      </PRismTooltip>
      <div v-else class="gate gate--none">
        <span class="gate__head"><span>Checks</span></span>
        <div class="gate__sign"></div>
        <div class="gate__text"><AskText :segments="checkWords" /></div>
      </div>
    </div>

    <h3 class="stats__heading">Stats</h3>
    <div class="tiles">
      <div v-for="group in groups" :key="group.id" class="tiles__group">
        <PRismTooltip
          v-for="stat in group.stats"
          :key="stat.id"
          :text="stat.tooltip"
          :disabled="stat.tooltip === ''"
          :as-child="true"
        >
          <PRismStat
            :icon="statIcon(stat)"
            :tone="stat.tone"
            :label="stat.label"
            :value="stat.value"
            :rest="stat.rest"
            :class="{ 'stat--verdicts': stat.id === 'reviews' }"
            size="md"
            :old="stat.old"
            tabindex="0"
          >
            <template #default>
              <template v-if="stat.id === 'reviews'">
                <template v-if="verdicts !== null && hasVerdicts(verdicts)">
                  <span class="verdicts" aria-hidden="true">
                    <span v-if="verdicts.approved > 0" class="verdict verdict--approved">
                      <Check aria-hidden="true" />{{ formatNumber(verdicts.approved) }}
                    </span>
                    <span v-if="verdicts.changesRequested > 0" class="verdict verdict--changes">
                      <X aria-hidden="true" />{{ formatNumber(verdicts.changesRequested) }}
                    </span>
                    <span v-if="verdicts.commented > 0" class="verdict verdict--commented">
                      <MessageSquare aria-hidden="true" />{{ formatNumber(verdicts.commented) }}
                    </span>
                  </span>
                  <span class="sr-only">{{ stat.tooltip }}</span>
                </template>
              </template>
              <span v-else-if="stat.note !== null" class="tiles__note">{{ stat.note }}</span>
            </template>
          </PRismStat>
        </PRismTooltip>
        <StatPlaceholder
          v-for="index in group.placeholders"
          :key="`${group.id}-placeholder-${index}`"
        />
      </div>
    </div>
  </div>
</template>

<style scoped>
.gates {
  display: grid;
  grid-template-columns: minmax(0, 1.9fr) minmax(0, 1fr) minmax(0, 1fr);
  gap: 8px;
  margin-top: 16px;
}

.gate {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
  padding: 9px 11px 10px;
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  background: var(--bg-2);
  --surface: var(--bg-2);
}

.gate__head {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  font-size: var(--fs-11);
  line-height: 16px;
  color: var(--text-faint);
}

.gate__head :deep(.count) {
  margin-left: auto;
  font-size: var(--fs-12);
  font-weight: 600;
}

.gate__sign {
  display: flex;
  align-items: center;
  height: 20px;
  min-width: 0;
}

.gate__meter {
  display: block;
  width: 100%;
  min-width: 0;
}

.gate__text {
  display: flex;
  font-variant-numeric: tabular-nums;
  align-items: center;
  gap: 0 10px;
  min-width: 0;
  font-size: var(--fs-11);
  line-height: 16px;
  color: var(--text-mute);
  white-space: nowrap;
  overflow: hidden;
}

.gate__text > * {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.gate__text :deep(b) {
  font-weight: 600;
  color: var(--text-strong);
}

.gate--none .gate__text {
  color: var(--text-faint);
}

.key {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  flex: none;
}

.key::before {
  content: "";
  flex: none;
  width: 8px;
  height: 4px;
  border-radius: 2px;
  background: var(--key);
}

.key--tall::before {
  height: 10px;
}

.stats__heading {
  margin: 14px 0 7px;
  font-size: var(--fs-11);
  font-weight: 600;
  line-height: 16px;
  color: var(--text-faint);
}

.tiles {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.tiles__group {
  display: grid;
  grid-auto-flow: column;
  grid-auto-columns: minmax(0, 1fr);
  gap: 8px;
  min-width: 0;
}

.tiles :deep(.stat) {
  min-height: 78px;
}

.tiles__note {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.verdicts {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.verdict {
  display: inline-flex;
  align-items: center;
  gap: 3px;
}

.verdict svg {
  display: block;
  flex: none;
  width: 11px;
  height: 11px;
  stroke-width: 2.5;
}

.verdict--approved {
  color: var(--success);
}

.verdict--changes {
  color: var(--danger);
}

.verdict--commented {
  color: var(--info);
}

@container detail (width < 569px) {
  .gates {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .gates > :first-child {
    grid-column: 1 / -1;
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
    align-items: stretch;
  }

  .tiles__group {
    display: flex;
    flex-direction: column;
    gap: 0;
    min-width: 0;
    /* Four lines, so loading and shorter groups keep the same height. */
    min-height: 116px;
    padding: 5px 11px;
    border: 1px solid var(--border-1);
    border-radius: var(--r-3);
    background: var(--bg-2);
    --surface: var(--bg-2);
  }

  .tiles__group :deep(.stat) {
    position: relative;
    flex-direction: row;
    align-items: center;
    gap: 6px;
    height: 26px;
    min-height: 0;
    padding: 0;
    border: 0;
    border-radius: 0;
    background: none;
  }

  .tiles__group :deep(.stat__label) {
    flex: 1 1 auto;
    min-width: 0;
  }

  .tiles__group :deep(.stat__value) {
    order: 2;
    flex: none;
    height: auto;
    margin-top: 0;
    font-size: var(--fs-12);
    font-weight: 600;
    letter-spacing: 0;
    line-height: 26px;
    color: var(--text-strong);
  }

  .tiles__group :deep(.stat__value--old) {
    color: var(--warning);
  }

  .tiles__group :deep(.stat__rest) {
    font-size: var(--fs-10);
  }

  .tiles__group :deep(.stat__note) {
    position: absolute;
    width: 1px;
    height: 1px;
    min-height: 0;
    padding: 0;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    clip-path: inset(50%);
    white-space: nowrap;
    border: 0;
  }

  .tiles__group :deep(.stat--verdicts .stat__note) {
    position: static;
    order: 1;
    flex: none;
    width: auto;
    height: auto;
    margin: 0;
    overflow: visible;
    clip: auto;
    clip-path: none;
    white-space: normal;
    min-height: 0;
    line-height: 26px;
  }
}
</style>
