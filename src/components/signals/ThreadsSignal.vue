<script setup lang="ts">
import { computed } from "vue";

import type { ThreadCounts } from "@/api/types";
import PRismCount from "@/components/ui/PRismCount.vue";
import PRismMeter from "@/components/ui/PRismMeter.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { threadParts, threadsCount, threadsLabel, threadsLength } from "@/lib/signals";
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
const count = computed(() => threadsCount(props.threads));
const label = computed(() => threadsLabel(props.threads));
const parts = computed(() => threadParts(props.threads));
const length = computed(() => threadsLength(props.threads));
</script>

<template>
  <PRismTooltip v-if="!empty" :disabled="!props.active" :as-child="true">
    <span class="threads" role="img" :aria-label="label">
      <PRismMeter class="threads__bar" :parts="parts" :length="length" size="row" />
      <PRismCount v-if="count !== null" :count="count" />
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
  grid-template-columns: minmax(0, 1fr) 34px;
  align-items: center;
  column-gap: 8px;
  width: 100%;
  height: 16px;
}

.threads__bar {
  min-width: 0;
}

@container list (width < 780px) {
  .threads {
    grid-template-columns: minmax(0, 1fr);
  }

  .threads :deep(.count) {
    display: none;
  }
}
</style>
