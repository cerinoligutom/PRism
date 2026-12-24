<script setup lang="ts">
import { computed } from "vue";

import type { CheckCounts } from "@/api/types";
import PRismCheckSign from "@/components/ui/PRismCheckSign.vue";
import PRismCount from "@/components/ui/PRismCount.vue";
import PRismTipText from "@/components/ui/PRismTipText.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { checksCount, checksLabel } from "@/lib/signals";

const props = withDefaults(
  defineProps<{
    checks: CheckCounts;
    starting?: boolean;
    active?: boolean;
  }>(),
  { starting: false, active: false },
);

const empty = computed(() => props.checks.state === "none" && !props.starting);
const label = computed(() => checksLabel(props.checks, props.starting));
const count = computed(() => checksCount(props.checks));
const finished = computed(() => props.checks.passed + props.checks.failed);
</script>

<template>
  <PRismTooltip v-if="!empty" :disabled="!props.active" :as-child="true">
    <span
      class="checks"
      :class="`checks--${props.checks.state}`"
      role="img"
      :aria-label="label"
    >
      <PRismCheckSign
        :state="props.checks.state"
        :done="finished"
        :total="props.checks.total"
      />
      <PRismCount v-if="count !== null" :count="count" />
    </span>
    <template #content>
      <PRismTipText :text="label" />
    </template>
  </PRismTooltip>
  <span v-else class="checks checks--empty" role="img" :aria-label="label" />
</template>

<style scoped>
.checks {
  display: flex;
  align-items: center;
  gap: 5px;
  width: 100%;
  height: 16px;
  white-space: nowrap;
}

@container list (width < 780px) {
  .checks :deep(.count) {
    display: none;
  }
}
</style>
