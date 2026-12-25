<script setup lang="ts">
import { formatNumber } from "@/lib/format";
import type { Count } from "@/lib/signals";

const props = defineProps<{
  count: Count;
}>();
</script>

<template>
  <span
    class="count"
    :class="props.count.tone === null ? null : ['count--toned', `tone--${props.count.tone}`]"
    aria-hidden="true"
  >{{ formatNumber(props.count.done) }}/{{ formatNumber(props.count.total) }}</span>
</template>

<style scoped>
.count {
  flex: none;
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  font-weight: 500;
  line-height: 16px;
  color: var(--text-mute);
  white-space: nowrap;
}

.count--toned {
  color: var(--tone-text);
}

.count--toned.tone--talk,
.count--toned.tone--stop {
  font-weight: 600;
}
</style>
