<script setup lang="ts">
import { computed } from "vue";
import { Hourglass } from "@lucide/vue";

import type { Row } from "@/api/types";
import { WAITING_EMPTY_TEXT, waitingLine } from "@/lib/asks";

const props = defineProps<{
  row: Row;
  now: number;
}>();

const text = computed<string>(() => {
  if (props.row.waiting.length === 0) {
    return props.row.section === "waiting" ? WAITING_EMPTY_TEXT : "";
  }
  return props.row.waiting
    .map((waiting) => waitingLine(waiting, { now: props.now, author: props.row.author?.login ?? null }).label)
    .join(" \u00b7 ");
});
</script>

<template>
  <div v-if="text.length > 0" class="waiting">
    <Hourglass class="icon icon--sm" aria-hidden="true" />
    <span class="ask__text">{{ text }}</span>
  </div>
</template>

<style scoped>
.icon {
  width: 16px;
  height: 16px;
  flex: none;
  stroke: currentColor;
  fill: none;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.icon--sm {
  width: 14px;
  height: 14px;
}

.waiting {
  display: flex;
  align-items: center;
  gap: 7px;
  height: 23px;
  font-size: var(--fs-12);
  color: var(--text-faint);
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.ask__text {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
