<script setup lang="ts">
import { computed } from "vue";

import type { Row } from "@/api/types";
import ChecksSignal from "@/components/signals/ChecksSignal.vue";
import ReviewersSignal from "@/components/signals/ReviewersSignal.vue";
import ThreadsSignal from "@/components/signals/ThreadsSignal.vue";
import PRismTipText from "@/components/ui/PRismTipText.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import {
  formatExactTime,
  formatRelativeAgo,
  formatStatusTime,
} from "@/lib/format";
import { checksStarting, standingText, type Standing } from "@/lib/signals";

const props = withDefaults(
  defineProps<{
    row: Row;
    now: number;
    state: Standing;
    active?: boolean;
    archived?: boolean;
  }>(),
  { active: false, archived: false },
);

const startingChecks = computed(() => checksStarting(props.row));
const standingLabel = computed(() => standingText(props.state));
const standingExact = computed<string | null>(() =>
  props.state.at === null ? null : formatExactTime(props.state.at),
);
const archivedTimeText = computed(
  () => `archived ${formatRelativeAgo(props.row.archived_at, props.now)}`,
);
const statusTimeText = computed<string>(() => {
  if (props.archived) return archivedTimeText.value;
  return props.state.at === null
    ? ""
    : formatStatusTime(props.row.status, props.state.at, props.now);
});
const archivedTooltip = computed(() =>
  formatExactTime(props.row.archived_at ?? props.row.updated_at),
);
</script>

<template>
  <div class="row__signals">
    <span><ThreadsSignal :threads="props.row.threads" :active="props.active" /></span>
    <span>
      <ReviewersSignal
        :reviewers="props.row.reviewers"
        :now="props.now"
        :active="props.active"
      />
    </span>
    <span>
      <ChecksSignal
        :checks="props.row.checks"
        :starting="startingChecks"
        :active="props.active"
      />
    </span>
    <PRismTooltip v-if="!props.archived" :disabled="!props.active" :as-child="true">
      <span class="status" :class="`status--${props.state.tone}`" aria-hidden="true">
        <b>{{ props.state.word }}</b>{{ " " }}
        <span class="status__time">{{ statusTimeText }}</span>
      </span>
      <template #content>
        <PRismTipText :text="standingLabel" :note="standingExact" />
      </template>
    </PRismTooltip>
    <span
      v-else
      class="status"
      :class="[`status--${props.state.tone}`, 'status--archived']"
    >
      <b>{{ props.state.word }}</b>{{ " " }}
      <PRismTooltip :text="archivedTooltip" :disabled="!props.active" :as-child="true">
        <span class="status__time">{{ statusTimeText }}</span>
      </PRismTooltip>
    </span>
  </div>
</template>

<style scoped>
.row__signals > span:not(.status) {
  display: flex;
  align-items: center;
  min-width: 0;
  height: 20px;
}

/* Its two lines share their baselines with the title and the line below it.
 * The second one keeps its place without a time, so that the marks beside it
 * stand at the same height in every row. */
.status {
  display: flex;
  flex-direction: column;
  padding-top: 1px;
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  line-height: 16px;
  color: var(--text-mute);
  white-space: nowrap;
}

.status b {
  font-weight: 500;
  line-height: 21px;
}

.status__time {
  min-height: 16px;
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
}

.status--stop b { color: var(--danger); }
.status--go b { color: var(--success); }
.status--moving b { color: var(--warning); }
.status--merged b { color: var(--merged); }

@container list (width < 780px) {
  .row__signals > span:not(.status) {
    height: 18px;
  }

  .row__signals .status {
    display: none;
  }
}

:root[data-density="compact"] .status {
  flex-direction: row;
  gap: 6px;
  align-items: baseline;
  padding-top: 0;
}

:root[data-density="compact"] .status b { line-height: 16px; }

:root[data-density="compact"] .status__time { min-height: 0; }

:root[data-density="compact"] .status--archived b::after { content: ","; }
</style>
