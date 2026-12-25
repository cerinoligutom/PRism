<script setup lang="ts">
import { computed } from "vue";
import { Check, Minus, X } from "@lucide/vue";

import type { CheckState } from "@/api/types";

const props = withDefaults(
  defineProps<{
    /** `none` while they're expected and none has started, `skipped` for one that checked nothing. */
    state: CheckState | "skipped";
    /** How far the running ones are. A quarter of the ring without it. */
    done?: number;
    total?: number;
    size?: 14 | 12;
  }>(),
  { done: 1, total: 4, size: 14 },
);

const CIRCUMFERENCE = 2 * Math.PI * 6;

const dash = computed<string | null>(() => {
  if (props.state !== "running" || props.total === 0) return null;
  const part = Math.max(0.06, props.done / props.total) * CIRCUMFERENCE;
  return `${part.toFixed(2)} ${CIRCUMFERENCE.toFixed(2)}`;
});
</script>

<template>
  <span class="check-sign" :class="`check-sign--${props.size}`" aria-hidden="true">
    <Check v-if="props.state === 'passed'" class="check-sign__tick" />
    <X v-else-if="props.state === 'failed'" class="check-sign__cross" />
    <Minus v-else-if="props.state === 'skipped'" class="check-sign__dash" />
    <svg v-else class="check-sign__ring" viewBox="0 0 16 16">
      <circle class="check-sign__track" cx="8" cy="8" r="6" />
      <circle v-if="dash !== null" class="check-sign__done" cx="8" cy="8" r="6" :stroke-dasharray="dash" />
    </svg>
  </span>
</template>

<style scoped>
.check-sign {
  display: inline-grid;
  place-items: center;
  flex: none;
  width: 14px;
  height: 14px;
}

.check-sign--12 {
  width: 12px;
  height: 12px;
}

.check-sign svg {
  display: block;
  width: 100%;
  height: 100%;
}

.check-sign__tick {
  stroke-width: 3;
  color: var(--success);
}

.check-sign__cross {
  stroke-width: 3;
  color: var(--danger);
}

.check-sign__dash {
  stroke-width: 2.5;
  color: var(--neutral);
}

.check-sign--12 .check-sign__tick,
.check-sign--12 .check-sign__cross {
  stroke-width: 3.5;
}

.check-sign__ring {
  transform: rotate(-90deg);
}

.check-sign__ring circle {
  fill: none;
  stroke-width: 3;
}

.check-sign__track {
  stroke: var(--bg-5);
}

.check-sign__done {
  stroke: var(--warning-mark);
}
</style>
