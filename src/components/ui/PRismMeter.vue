<script setup lang="ts">
import { computed } from "vue";

import type { Part } from "@/lib/signals";

const props = withDefaults(
  defineProps<{
    parts: readonly Part[];
    length?: number;
    size?: "row" | "pane";
  }>(),
  { length: 1, size: "row" },
);

const visibleParts = computed(() => props.parts.filter((part) => part.count > 0));

const rootStyle = computed<Record<string, string>>(() => ({
  "--length": String(props.length),
}));

function partStyle(count: number): Record<string, string> {
  return { flex: `${count} 1 0` };
}
</script>

<template>
  <span
    class="meter"
    :class="`meter--${props.size}`"
    :style="rootStyle"
    aria-hidden="true"
  >
    <i
      v-for="(part, index) in visibleParts"
      :key="`${part.kind}-${index}`"
      :class="`meter__${part.kind}`"
      :style="partStyle(part.count)"
    />
  </span>
</template>

<style scoped>
.meter {
  display: flex;
  align-items: center;
  gap: 2px;
  width: calc(var(--length, 1) * 100%);
  height: 12px;
}

.meter i {
  display: block;
  min-width: 6px;
  height: 4px;
  border-radius: 2px;
}

.meter .meter__you,
.meter .meter__failed {
  min-width: 8px;
  height: 12px;
}

.meter .meter__open,
.meter .meter__running {
  height: 8px;
}

.meter--pane {
  height: 14px;
}

.meter--pane i {
  height: 5px;
  border-radius: 2.5px;
}

.meter--pane .meter__you,
.meter--pane .meter__failed {
  min-width: 10px;
  height: 14px;
  border-radius: 3px;
}

.meter--pane .meter__open,
.meter--pane .meter__running {
  height: 9px;
  border-radius: 3px;
}

.meter__you {
  background: var(--accent);
}

.meter__open {
  background: var(--thread-open);
}

.meter__failed {
  background: var(--danger);
}

.meter__running {
  background: var(--warning-mark);
}

.meter__resolved,
.meter__finished {
  background: var(--settled);
}

.meter__left {
  background: var(--bg-5);
}
</style>
