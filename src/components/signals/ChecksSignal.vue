<script setup lang="ts">
import { computed } from "vue";
import { Check } from "@lucide/vue";

import type { CheckCounts } from "@/api/types";
import PRismMark from "@/components/ui/PRismMark.vue";
import PRismRing from "@/components/ui/PRismRing.vue";
import PRismTipText from "@/components/ui/PRismTipText.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatNumber } from "@/lib/format";
import { checksLabel } from "@/lib/signals";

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
const finished = computed(() => props.checks.passed + props.checks.failed);
/** From 100 on, both numbers are too long for the column. The ring shows the share then. */
const runningNumber = computed(() =>
  props.checks.total < 100
    ? `${formatNumber(finished.value)}/${formatNumber(props.checks.total)}`
    : formatNumber(finished.value),
);
</script>

<template>
  <PRismTooltip v-if="!empty" :disabled="!props.active" :as-child="true">
    <span
      class="checks"
      :class="`checks--${props.checks.state}`"
      role="img"
      :aria-label="label"
    >
      <template v-if="props.checks.state === 'passed'">
        <Check class="checks__tick" aria-hidden="true" />
        <span class="checks__number">{{ formatNumber(props.checks.total) }}</span>
      </template>
      <template v-else-if="props.checks.state === 'failed'">
        <PRismMark kind="stop" />
        <span class="checks__number">{{ formatNumber(props.checks.failed) }}</span>
      </template>
      <template v-else-if="props.checks.state === 'running'">
        <PRismRing :done="finished" :total="props.checks.total" />
        <span class="checks__number">{{ runningNumber }}</span>
      </template>
      <PRismRing v-else :done="0" :total="0" />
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
  font-family: var(--font-sans);
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  font-weight: 500;
  line-height: 16px;
  color: var(--text-faint);
  white-space: nowrap;
}

.checks--failed {
  color: var(--danger);
  font-weight: 700;
}

.checks--running {
  color: var(--text-mute);
}

.checks__tick {
  display: block;
  flex: none;
  width: 14px;
  height: 14px;
  margin: 0 1px;
  stroke-width: 2.5;
  color: var(--success);
}

.checks__number {
  font: inherit;
  font-variant-numeric: tabular-nums;
}

@container list (width < 460px) {
  .checks__number {
    display: none;
  }
}

@container list (width > 0px) and (width < 780px) {
  :root[data-density="compact"] .checks__number {
    display: none;
  }
}
</style>
