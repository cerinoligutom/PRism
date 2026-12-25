<script setup lang="ts">
import { computed, type Component } from "vue";
import {
  Check,
  Eye,
  GitMerge,
  GitPullRequest,
  GitPullRequestClosed,
  MessageSquare,
  MessageSquareCode,
  X,
} from "@lucide/vue";

import type { WorkPart, WorkSpan, WorkStats } from "@/api/types";
import PRismLines from "@/components/ui/PRismLines.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatNumber } from "@/lib/format";
import { chartScale } from "@/lib/workStats";
import { barLabel, barWords, rangeLabel, type WorkRange } from "@/lib/workSpan";

type ChartKind = "merged" | "reviewed";

interface ChartConfig {
  readonly title: string;
  readonly totalLabel: string;
  readonly icon: Component;
  readonly tone: "merged" | "review";
  readonly nothing: string;
  readonly column: string;
}

const CONFIG: Record<ChartKind, ChartConfig> = {
  merged: {
    title: "Your pull requests merged",
    totalLabel: "merged",
    icon: GitMerge,
    tone: "merged",
    nothing: "Nothing merged in this time",
    column: "Merged",
  },
  reviewed: {
    title: "Pull requests you reviewed",
    totalLabel: "reviewed",
    icon: Eye,
    tone: "review",
    nothing: "Nothing reviewed in this time",
    column: "Reviewed",
  },
};

const props = defineProps<{
  kind: ChartKind;
  stats: WorkStats;
  range: WorkRange;
  span: WorkSpan;
  now: number;
}>();

const config = computed(() => CONFIG[props.kind]);

function valueOf(part: WorkPart): number {
  return props.kind === "merged" ? part.merged : part.reviewed;
}

const values = computed(() => props.stats.parts.map(valueOf));
const total = computed(() => values.value.reduce((sum, value) => sum + value, 0));
const maxValue = computed(() =>
  values.value.reduce((highest, value) => Math.max(highest, value), 0),
);
const ticks = computed(() => chartScale(maxValue.value));
const scaleTop = computed(() => ticks.value[ticks.value.length - 1] ?? 0);
const topIndex = computed(() =>
  maxValue.value > 0 ? values.value.lastIndexOf(maxValue.value) : -1,
);
const headTotal = computed(
  () => `${formatNumber(total.value)} in ${rangeLabel(props.range)}`,
);

function shareOf(value: number): number {
  if (scaleTop.value <= 0) return 0;
  return value / scaleTop.value;
}

function positionOf(value: number): string {
  return `${shareOf(value) * 100}%`;
}

function tooltipFor(index: number): string {
  const part = props.stats.parts[index];
  const value = part === undefined ? 0 : valueOf(part);
  return `${barWords(props.range, props.span, index)}: ${formatNumber(value)} ${config.value.totalLabel}`;
}

function labelFor(index: number): string {
  return barLabel(props.range, props.span, index, props.now) ?? "";
}
</script>

<template>
  <section class="stats-chart" :class="`tone--${config.tone}`">
    <div class="stats-chart__head">
      <component :is="config.icon" class="stats-chart__icon" aria-hidden="true" />
      <span class="stats-chart__title">{{ config.title }}</span>
      <span class="stats-chart__total">{{ headTotal }}</span>
    </div>

    <div class="stats-chart__drawing" aria-hidden="true">
      <div class="stats-chart__chart">
        <div class="stats-chart__ticks">
          <span
            v-for="tick in ticks"
            :key="tick"
            :style="{ bottom: positionOf(tick) }"
          >{{ formatNumber(tick) }}</span>
        </div>
        <div class="stats-chart__plot">
          <div
            v-for="tick in ticks"
            :key="`line-${tick}`"
            class="stats-chart__line"
            :class="{ 'stats-chart__line--base': tick === 0 }"
            :style="{ bottom: positionOf(tick) }"
          />
          <div class="stats-chart__bars">
            <PRismTooltip
              v-for="(part, index) in props.stats.parts"
              :key="part.from"
              :text="tooltipFor(index)"
              :as-child="true"
            >
              <div
                class="stats-chart__slot"
                :class="{ 'stats-chart__slot--running': index === props.stats.parts.length - 1 }"
                :style="{ '--share': shareOf(valueOf(part)) }"
              >
                <div v-if="valueOf(part) > 0" class="stats-chart__bar" />
                <span v-if="index === topIndex" class="stats-chart__top">
                  {{ formatNumber(valueOf(part)) }}
                </span>
              </div>
            </PRismTooltip>
          </div>
          <span v-if="maxValue === 0" class="stats-chart__nothing">{{ config.nothing }}</span>
        </div>
        <div class="stats-chart__days">
          <span v-for="(part, index) in props.stats.parts" :key="`day-${part.from}`">
            {{ labelFor(index) }}
          </span>
        </div>
      </div>
    </div>

    <table class="sr-only">
      <caption>{{ config.title }}</caption>
      <thead>
        <tr>
          <th scope="col">When</th>
          <th scope="col">{{ config.column }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="(part, index) in props.stats.parts" :key="`row-${part.from}`">
          <th scope="row">{{ barWords(props.range, props.span, index) }}</th>
          <td>{{ formatNumber(valueOf(part)) }}</td>
        </tr>
      </tbody>
    </table>

    <div class="stats-chart__facts">
      <template v-if="props.kind === 'merged'">
        <span class="stats-chart__fact tone--go">
          <GitPullRequest class="stats-chart__fact-icon" aria-hidden="true" />
          <b>{{ formatNumber(props.stats.now.opened) }}</b> opened
        </span>
        <span class="stats-chart__fact tone--stop">
          <GitPullRequestClosed class="stats-chart__fact-icon" aria-hidden="true" />
          <b>{{ formatNumber(props.stats.now.closed) }}</b> closed without merging
        </span>
        <span class="stats-chart__fact">
          <PRismLines
            :added="props.stats.now.additions"
            :removed="props.stats.now.deletions"
            :active="true"
          />
          in what was merged
        </span>
      </template>
      <template v-else>
        <span class="stats-chart__fact tone--go">
          <Check class="stats-chart__fact-icon" aria-hidden="true" />
          <b>{{ formatNumber(props.stats.now.approved) }}</b> approved
        </span>
        <span class="stats-chart__fact tone--stop">
          <X class="stats-chart__fact-icon" aria-hidden="true" />
          <b>{{ formatNumber(props.stats.now.changes_requested) }}</b> changes requested
        </span>
        <span class="stats-chart__fact tone--review">
          <MessageSquare class="stats-chart__fact-icon" aria-hidden="true" />
          <b>{{ formatNumber(props.stats.now.commented) }}</b> commented
        </span>
        <span class="stats-chart__fact">
          <MessageSquareCode class="stats-chart__fact-icon" aria-hidden="true" />
          <b>{{ formatNumber(props.stats.now.code_comments) }}</b> comments on code
        </span>
      </template>
    </div>
  </section>
</template>

<style scoped>
.stats-chart {
  min-width: 0;
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  background: var(--bg-2);
  --surface: var(--bg-2);
}

.stats-chart__head {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 40px;
  padding: 0 14px;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
}

.stats-chart__icon {
  flex: none;
  width: 15px;
  height: 15px;
  stroke-width: 2.25;
  color: var(--tone);
}

.stats-chart__title {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.stats-chart__total {
  margin-left: auto;
  flex: none;
  font-size: var(--fs-11);
  font-weight: 500;
  color: var(--text-faint);
  white-space: nowrap;
}

.stats-chart__drawing {
  padding: 16px 14px 0 8px;
}

.stats-chart__chart {
  display: grid;
  grid-template-columns: 26px minmax(0, 1fr);
}

.stats-chart__ticks {
  position: relative;
  height: 132px;
  font-size: var(--fs-10);
  line-height: 1;
  color: var(--text-faint);
  font-variant-numeric: tabular-nums;
}

.stats-chart__ticks span {
  position: absolute;
  right: 7px;
  transform: translateY(50%);
}

.stats-chart__plot {
  position: relative;
  height: 132px;
  min-width: 0;
}

.stats-chart__line {
  position: absolute;
  left: 0;
  right: 0;
  height: 1px;
  background: var(--border-1);
}

.stats-chart__line--base {
  background: var(--border-2);
}

.stats-chart__bars {
  position: absolute;
  inset: 0;
  display: flex;
}

.stats-chart__slot {
  position: relative;
  flex: 1 1 0;
  display: flex;
  justify-content: center;
  align-items: flex-end;
  min-width: 0;
}

.stats-chart__slot:hover {
  background: color-mix(in oklab, var(--text) 6%, transparent);
}

.stats-chart__bar {
  width: min(24px, calc(100% - 3px));
  height: calc(var(--share) * 100%);
  border-radius: 4px 4px 0 0;
  background: var(--tone);
}

.stats-chart__slot--running .stats-chart__bar {
  opacity: 0.62;
}

.stats-chart__top {
  position: absolute;
  left: 50%;
  bottom: calc(var(--share) * 100% + 4px);
  transform: translateX(-50%);
  font-size: var(--fs-10);
  font-weight: 600;
  line-height: 12px;
  color: var(--text-strong);
  white-space: nowrap;
  pointer-events: none;
}

.stats-chart__nothing {
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
  font-size: var(--fs-12);
  color: var(--text-faint);
  white-space: nowrap;
  pointer-events: none;
}

.stats-chart__days {
  grid-column: 2;
  display: flex;
  height: 22px;
  font-size: var(--fs-10);
  color: var(--text-faint);
}

.stats-chart__days span {
  flex: 1 1 0;
  min-width: 0;
  display: flex;
  justify-content: center;
  align-items: center;
  white-space: nowrap;
}

.stats-chart__facts {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 16px;
  margin: 6px 14px 0;
  padding: 10px 0 12px;
  border-top: 1px solid var(--border-1);
  font-size: var(--fs-11);
  line-height: 18px;
  color: var(--text-mute);
}

.stats-chart__fact {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  white-space: nowrap;
}

.stats-chart__fact b {
  font-weight: 600;
  color: var(--text-strong);
  font-variant-numeric: tabular-nums;
}

.stats-chart__fact-icon {
  flex: none;
  width: 13px;
  height: 13px;
  stroke-width: 2.75;
  color: var(--tone, var(--text-faint));
}
</style>
