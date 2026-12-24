<script setup lang="ts">
import { computed } from "vue";
import { Clock } from "@lucide/vue";

import type { Row, Stats } from "@/api/types";
import AskText from "@/components/ui/AskText.vue";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismMeter from "@/components/ui/PRismMeter.vue";
import PRismTipText from "@/components/ui/PRismTipText.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import ReviewersSignal from "@/components/signals/ReviewersSignal.vue";
import ReviewersTip from "@/components/signals/ReviewersTip.vue";
import ThreadsTip from "@/components/signals/ThreadsTip.vue";
import { formatNumber } from "@/lib/format";
import { activitySummary, durationCells } from "@/lib/pullRequestStats";
import {
  checkParts,
  checksLabel,
  checksStarting,
  checksWords,
  reviewsWords,
  threadParts,
  threadsLabel,
} from "@/lib/signals";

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

const threads = computed(() => props.row.threads);
const threadsTotal = computed(
  () => props.row.threads.needs_you + props.row.threads.open + props.row.threads.resolved,
);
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
const reviews = computed(() => reviewsWords(props.row.reviewers));

const checks = computed(() => props.row.checks);
const starting = computed(() => checksStarting(props.row));
const checkWords = computed(() => checksWords(props.row.checks, starting.value));

const durations = computed(() =>
  props.stats === null ? [] : durationCells(props.stats, props.now),
);

const activity = computed(() =>
  props.stats === null ? null : activitySummary(props.stats, props.now),
);
const activityPeopleText = computed(() => {
  const value = activity.value;
  if (value === null) return "";
  return value.line.slice(0, value.line.length - value.botText.length);
});
</script>

<template>
  <div class="stats">
    <div class="gates">
      <PRismTooltip v-if="threadsTotal > 0" :as-child="true">
        <div class="gate">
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
        <div class="gate__sign"></div>
        <div class="gate__text"><span>No threads yet</span></div>
      </div>

      <PRismTooltip v-if="hasReviewers" :as-child="true">
        <div class="gate">
          <div class="gate__sign">
            <ReviewersSignal :reviewers="row.reviewers" :now="now" :places="4" />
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
        <div class="gate__sign"></div>
        <div class="gate__text"><span>Nobody was asked</span></div>
      </div>

      <PRismTooltip v-if="checks.state !== 'none'" :as-child="true">
        <div class="gate">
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
        <div class="gate__sign"></div>
        <div class="gate__text"><AskText :segments="checkWords" /></div>
      </div>
    </div>

    <div v-if="durations.length > 0" class="paces">
      <PRismTooltip
        v-for="cell in durations"
        :key="cell.id"
        :text="cell.tooltip"
        :as-child="true"
      >
        <div class="pace" tabindex="0">
          <div class="pace__line">
            <b class="pace__value" :class="{ 'pace__value--old': cell.old }">
              <Clock v-if="cell.old" class="pace__clock" aria-hidden="true" />
              {{ cell.value }}
            </b>{{ " " }}<span class="pace__words">{{ cell.words }}</span>
          </div>
        </div>
      </PRismTooltip>
    </div>

    <div v-if="activity !== null && activity.line !== ''" class="activity">
      <span v-if="activity.participants.length > 0" class="activity__people">
        <PRismAvatar
          v-for="person in activity.participants"
          :key="person.login"
          :login="person.login"
          :avatar-url="person.avatar_url"
          size="sm"
          :tooltip="person.login"
        />
      </span>
      <PRismTooltip
        :text="activity.tooltip"
        :disabled="activity.tooltip === ''"
        :as-child="true"
      >
        <span class="activity__line" :tabindex="activity.tooltip === '' ? undefined : 0">{{ activityPeopleText }}<span
            v-if="activity.botText !== ''"
            class="activity__bots"
          >{{ activity.botText }}</span></span>
      </PRismTooltip>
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
  gap: 5px;
  min-width: 0;
  padding: 9px 11px;
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  background: var(--bg-2);
  --surface: var(--bg-2);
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

.paces {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px 20px;
  margin-top: 12px;
}

.pace {
  min-width: 0;
}

.pace__line {
  display: flex;
  align-items: baseline;
  gap: 6px;
  min-width: 0;
  font-size: var(--fs-11);
  line-height: 16px;
  color: var(--text-faint);
  white-space: nowrap;
  overflow: hidden;
}

.pace__value {
  font-size: var(--fs-12);
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  color: var(--text-strong);
}

.pace__value--old {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  color: var(--warning);
}

.pace__clock {
  flex: none;
  width: 11px;
  height: 11px;
  stroke-width: 3;
  color: var(--warning-mark);
}

.activity {
  display: flex;
  font-variant-numeric: tabular-nums;
  align-items: center;
  gap: 9px;
  flex-wrap: wrap;
  margin-top: 12px;
  min-width: 0;
  font-size: var(--fs-11);
  color: var(--text-faint);
}

.activity__people {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  flex: none;
}

.activity__line {
  min-width: 0;
  overflow-wrap: anywhere;
  color: var(--text-mute);
}

.activity__bots {
  color: var(--text-faint);
}

@container detail (width < 639px) {
  .activity__people {
    display: none;
  }
}

@container detail (width < 569px) {
  .gates {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .gates > :first-child {
    grid-column: 1 / -1;
  }

  .paces {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
