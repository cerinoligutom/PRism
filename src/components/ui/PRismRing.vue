<script setup lang="ts">
import { computed } from "vue";

const props = withDefaults(
  defineProps<{
    done: number;
    total: number;
    size?: 16 | 12;
  }>(),
  { size: 16 },
);

const CIRCUMFERENCE = 2 * Math.PI * 6.5;

const dash = computed<string | null>(() => {
  if (props.total === 0) return null;
  const part = Math.max(0.06, props.done / props.total) * CIRCUMFERENCE;
  return `${part.toFixed(2)} ${CIRCUMFERENCE.toFixed(2)}`;
});
</script>

<template>
  <svg
    class="check-ring"
    :class="{ 'check-ring--sm': props.size === 12 }"
    viewBox="0 0 16 16"
    aria-hidden="true"
  >
    <circle class="check-ring__track" cx="8" cy="8" r="6.5" />
    <circle v-if="dash !== null" class="check-ring__done" cx="8" cy="8" r="6.5" :stroke-dasharray="dash" />
  </svg>
</template>

<style scoped>
.check-ring {
  width: 16px;
  height: 16px;
  transform: rotate(-90deg);
  flex: none;
}

.check-ring--sm {
  width: 12px;
  height: 12px;
}

.check-ring circle {
  fill: none;
  stroke-width: 3;
}

.check-ring__track {
  stroke: var(--bg-5);
}

.check-ring__done {
  stroke: var(--warning-mark);
}
</style>
