<script setup lang="ts">
import { computed } from "vue";
import { Check, LoaderCircle, X } from "@lucide/vue";

import type { CheckCounts } from "@/api/types";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatNumber } from "@/lib/format";

const props = withDefaults(
  defineProps<{
    checks: CheckCounts;
    /** Tooltips are enabled only while the row is hovered or focused. */
    active?: boolean;
    /** Hide the empty placeholder in the narrow list, where it says nothing. */
    hideEmpty?: boolean;
  }>(),
  { active: false, hideEmpty: false },
);

const finished = computed(() => props.checks.passed + props.checks.failed);

const text = computed<string>(() => {
  switch (props.checks.state) {
    case "passed":
      return formatNumber(props.checks.total);
    case "failed":
      return `${formatNumber(props.checks.failed)}/${formatNumber(props.checks.total)}`;
    case "running":
      return `${formatNumber(finished.value)}/${formatNumber(props.checks.total)}`;
    default:
      return "-";
  }
});

const label = computed<string>(() => {
  switch (props.checks.state) {
    case "passed":
      return `Checks passed: ${formatNumber(props.checks.passed)} of ${formatNumber(props.checks.total)}`;
    case "failed":
      return `${formatNumber(props.checks.failed)} of ${formatNumber(props.checks.total)} checks failed`;
    case "running":
      return `Checks running: ${formatNumber(finished.value)} of ${formatNumber(props.checks.total)} finished`;
    default:
      return "No checks";
  }
});

const tooltipText = computed<string>(() => {
  switch (props.checks.state) {
    case "passed":
      return `${formatNumber(props.checks.passed)} of ${formatNumber(props.checks.total)} passed`;
    case "failed":
      return `${formatNumber(props.checks.failed)} of ${formatNumber(props.checks.total)} failed`;
    case "running":
      return `${formatNumber(finished.value)} of ${formatNumber(props.checks.total)} finished`;
    default:
      return "No checks";
  }
});
</script>

<template>
  <PRismTooltip
    v-if="!props.hideEmpty || props.checks.state !== 'none'"
    :text="tooltipText"
    :disabled="!props.active"
    :as-child="true"
  >
    <span v-if="props.checks.state === 'none'" class="none" role="img" aria-label="No checks">
      -
    </span>
    <span
      v-else
      class="checks"
      :class="`checks--${props.checks.state}`"
      role="img"
      :aria-label="label"
    >
      <Check v-if="props.checks.state === 'passed'" class="icon icon--xs" aria-hidden="true" />
      <X v-else-if="props.checks.state === 'failed'" class="icon icon--xs" aria-hidden="true" />
      <LoaderCircle
        v-else-if="props.checks.state === 'running'"
        class="icon icon--xs"
        aria-hidden="true"
      />
      <span>{{ text }}</span>
    </span>
  </PRismTooltip>
</template>

<style scoped>
.checks {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  line-height: 20px;
  white-space: nowrap;
}

.checks--passed {
  color: var(--success);
}

.checks--failed {
  color: var(--danger);
}

.checks--running {
  color: var(--warning);
}

.none {
  color: var(--text-disabled);
}

:root[data-density="compact"] .checks {
  font-family: var(--font-mono);
  font-size: var(--fs-10);
}
</style>
