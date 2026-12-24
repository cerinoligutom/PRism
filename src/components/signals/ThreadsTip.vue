<script setup lang="ts">
import { computed } from "vue";

import type { ThreadCounts } from "@/api/types";
import { formatNumber } from "@/lib/format";
import { threadParts, threadsLabel, type Part } from "@/lib/signals";

const props = defineProps<{
  threads: ThreadCounts;
}>();

const total = computed(
  () => props.threads.needs_you + props.threads.open + props.threads.resolved,
);
const resolvedOnly = computed(
  () => total.value > 0 && props.threads.needs_you + props.threads.open === 0,
);
const quietTotal = computed(
  () => `${formatNumber(total.value)} ${total.value === 1 ? "thread" : "threads"}`,
);
const parts = computed(() => threadParts(props.threads));
const label = computed(() => threadsLabel(props.threads));

function partText(part: Part): string {
  switch (part.kind) {
    case "you":
      return `${formatNumber(part.count)} ${part.count === 1 ? "needs you" : "need you"}`;
    case "open":
      return `${formatNumber(part.count)} open`;
    case "resolved":
      return `${formatNumber(part.count)} resolved`;
    default:
      return "";
  }
}
</script>

<template>
  <div class="tip-grid">
    <template v-if="resolvedOnly">
      <span class="tip-grid__sign" aria-hidden="true">
        <i class="tip-swatch tip-swatch--resolved" />
      </span>
      <span class="tip-grid__text">{{ label }}</span>
    </template>
    <template v-else-if="total > 0">
      <span class="tip-grid__quiet">{{ quietTotal }}</span>
      <template v-for="part in parts" :key="part.kind">
        <span class="tip-grid__sign" aria-hidden="true">
          <i class="tip-swatch" :class="`tip-swatch--${part.kind}`" />
        </span>
        <span class="tip-grid__text">{{ partText(part) }}</span>
      </template>
    </template>
  </div>
</template>

<style scoped>
.tip-grid {
  display: grid;
  grid-template-columns: 20px minmax(0, 1fr);
  align-items: center;
  row-gap: 3px;
  white-space: normal;
}

.tip-grid__quiet {
  grid-column: 1 / -1;
  font-size: var(--fs-11);
  color: var(--text-faint);
}

.tip-grid__sign {
  display: inline-flex;
  align-items: center;
  height: 18px;
}

.tip-swatch {
  display: block;
  width: 12px;
  height: 4px;
  border-radius: 2px;
}

.tip-swatch--you {
  height: 12px;
  background: var(--accent);
}

.tip-swatch--open {
  height: 8px;
  background: var(--thread-open);
}

.tip-swatch--resolved {
  background: var(--settled);
}

.tip-grid__text {
  font-size: var(--fs-12);
  line-height: 1.5;
  color: var(--text);
}
</style>
