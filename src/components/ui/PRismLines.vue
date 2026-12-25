<script setup lang="ts">
import { computed } from "vue";

import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatNumber } from "@/lib/format";
import { lineBlocks } from "@/lib/lines";

const props = withDefaults(
  defineProps<{
    added: number;
    removed: number;
    /** With the five blocks GitHub draws for how much of it was added. */
    blocks?: boolean;
    /** Has its tooltip. Rows turn it on under the pointer only. */
    active?: boolean;
  }>(),
  { blocks: false, active: false },
);

const shares = computed(() => lineBlocks(props.added, props.removed));
const label = computed(
  () =>
    `${formatNumber(props.added)} ${props.added === 1 ? "line" : "lines"} added, ${formatNumber(props.removed)} removed`,
);
</script>

<template>
  <PRismTooltip :text="label" :disabled="!props.active" :as-child="true">
    <span class="lines">
      <span class="lines__added" aria-hidden="true">+{{ formatNumber(props.added) }}</span>
      <span class="lines__removed" aria-hidden="true">-{{ formatNumber(props.removed) }}</span>
      <span v-if="props.blocks" class="lines__blocks" aria-hidden="true">
        <i v-for="(kind, index) in shares" :key="index" :class="`lines__block--${kind}`" />
      </span>
      <span class="sr-only">{{ label }}</span>
    </span>
  </PRismTooltip>
</template>

<style scoped>
.lines {
  display: inline-flex;
  align-items: center;
  flex: none;
  gap: 0.35em;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.lines__added {
  color: var(--success);
}

.lines__removed {
  color: var(--danger);
}

.lines__blocks {
  display: inline-flex;
  gap: 2px;
  margin-left: 3px;
}

.lines__blocks i {
  width: 8px;
  height: 8px;
  border-radius: 2px;
  background: var(--bg-5);
}

.lines__blocks .lines__block--added {
  background: var(--success);
}

.lines__blocks .lines__block--removed {
  background: var(--danger);
}
</style>
