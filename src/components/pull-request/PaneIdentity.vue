<script setup lang="ts">
import { computed } from "vue";

import type { Row } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismLabel from "@/components/ui/PRismLabel.vue";
import PRismMark from "@/components/ui/PRismMark.vue";
import PRismTipText from "@/components/ui/PRismTipText.vue";
import PRismTitle from "@/components/ui/PRismTitle.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatExactTime, formatNumber } from "@/lib/format";
import { DELETED_ACCOUNT } from "@/lib/names";
import { standings, standingText, type Standing } from "@/lib/signals";

const props = defineProps<{
  row: Row;
  now: number;
}>();

const author = computed<string>(() => props.row.author?.login ?? DELETED_ACCOUNT);
const pills = computed<readonly Standing[]>(() => standings(props.row, props.now));

function pillClass(state: Standing): string[] {
  return state.tone === "quiet" ? ["pill"] : ["pill", `pill--${state.tone}`];
}

function pillNote(state: Standing): string | null {
  return state.at === null ? null : formatExactTime(state.at);
}
</script>

<template>
  <div class="identity">
    <h2 class="detail__title"><PRismTitle :title="row.title" /></h2>
    <div class="detail__meta">
      <PRismTooltip
        v-for="state in pills"
        :key="`${state.mark}-${state.label}`"
        :as-child="true"
      >
        <span :class="pillClass(state)">
          <PRismMark :kind="state.mark" />
          {{ state.label }}<span v-if="state.gap !== null" class="sr-only">, {{ state.gap }}</span>
        </span>
        <template #content>
          <PRismTipText :text="standingText(state)" :note="pillNote(state)" />
        </template>
      </PRismTooltip>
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
      <span class="detail__size">+{{ formatNumber(row.additions) }} -{{ formatNumber(row.deletions) }}</span>
      <span class="detail__size">{{ formatNumber(row.changed_files) }} {{ row.changed_files === 1 ? "file" : "files" }}</span>
      <PRismLabel
        v-for="label in row.labels"
        :key="label.name"
        :name="label.name"
        :color="label.color"
      />
    </div>
  </div>
</template>

<style scoped>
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

.detail__size {
  font-variant-numeric: tabular-nums;
}

.pill {
  display: inline-flex;
  font-variant-numeric: tabular-nums;
  align-items: center;
  gap: 6px;
  height: 24px;
  padding: 0 10px 0 5px;
  border-radius: var(--r-pill);
  font-size: var(--fs-11);
  font-weight: 600;
  white-space: nowrap;
  background: var(--bg-4);
  color: var(--text-mute);
}

.pill--stop {
  background: var(--danger-bg);
  color: var(--danger);
}

.pill--go {
  background: var(--success-bg);
  color: var(--success);
}

.pill--moving {
  background: var(--warning-bg);
  color: var(--warning);
}

.pill--merged {
  background: var(--merged-bg);
  color: var(--merged);
}

.mono {
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
}
</style>
