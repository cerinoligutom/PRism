<script setup lang="ts">
import { computed } from "vue";

import type { ThreadCounts } from "@/api/types";
import PRismMeter from "@/components/ui/PRismMeter.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatNumber } from "@/lib/format";
import { threadParts, threadsLabel, threadsLength } from "@/lib/signals";
import ThreadsTip from "./ThreadsTip.vue";

const props = withDefaults(
  defineProps<{
    threads: ThreadCounts;
    active?: boolean;
  }>(),
  { active: false },
);

const total = computed(
  () => props.threads.needs_you + props.threads.open + props.threads.resolved,
);
const empty = computed(() => total.value === 0);
const count = computed(() => (props.threads.needs_you > 0 ? props.threads.needs_you : props.threads.open));
const label = computed(() => threadsLabel(props.threads));
const parts = computed(() => threadParts(props.threads));
const length = computed(() => threadsLength(props.threads));
</script>

<template>
  <PRismTooltip v-if="!empty" :disabled="!props.active" :as-child="true">
    <span
      class="threads"
      :class="{ 'threads--you': props.threads.needs_you > 0 }"
      role="img"
      :aria-label="label"
    >
      <span class="threads__count">{{ count > 0 ? formatNumber(count) : "" }}</span>
      <PRismMeter class="threads__bar" :parts="parts" :length="length" size="row" />
    </span>
    <template #content>
      <ThreadsTip :threads="props.threads" />
    </template>
  </PRismTooltip>
  <span v-else class="threads threads--empty" role="img" :aria-label="label" />
</template>

<style scoped>
.threads {
  display: grid;
  grid-template-columns: 18px minmax(0, 1fr);
  align-items: center;
  column-gap: 6px;
  width: 100%;
  height: 16px;
}

.threads__count {
  justify-self: end;
  font-family: var(--font-sans);
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  font-weight: 500;
  line-height: 16px;
  color: var(--text-mute);
  white-space: nowrap;
}

.threads--you .threads__count {
  color: var(--accent-strong);
  font-weight: 700;
}

.threads__bar {
  min-width: 0;
}

@container list (width < 780px) {
  .threads {
    grid-template-columns: 14px minmax(0, 1fr);
    column-gap: 5px;
  }

  .threads__count {
    font-size: var(--fs-10);
  }
}
</style>
