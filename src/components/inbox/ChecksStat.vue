<script setup lang="ts">
import { computed, type Component } from "vue";
import { Check, LoaderCircle, X } from "@lucide/vue";

import type { CheckCounts } from "@/api/types";

const props = defineProps<{ checks: CheckCounts }>();

const finished = computed(() => props.checks.passed + props.checks.failed);

const icon = computed<Component | null>(() => {
  switch (props.checks.state) {
    case "passed":
      return Check;
    case "failed":
      return X;
    case "running":
      return LoaderCircle;
    default:
      return null;
  }
});

const text = computed<string>(() => {
  switch (props.checks.state) {
    case "passed":
      return String(props.checks.total);
    case "failed":
      return `${props.checks.failed}/${props.checks.total}`;
    case "running":
      return `${finished.value}/${props.checks.total}`;
    default:
      return "-";
  }
});

const label = computed<string>(() => {
  switch (props.checks.state) {
    case "passed":
      return `Checks passed: ${props.checks.passed} of ${props.checks.total}`;
    case "failed":
      return `${props.checks.failed} of ${props.checks.total} checks failed`;
    case "running":
      return `Checks running: ${finished.value} of ${props.checks.total} finished`;
    default:
      return "No checks";
  }
});
</script>

<template>
  <span
    v-if="props.checks.state === 'none'"
    class="checks none"
    role="img"
    aria-label="No checks"
  >
    -
  </span>
  <span
    v-else
    class="checks"
    :class="`checks--${props.checks.state}`"
    role="img"
    :aria-label="label"
  >
    <component :is="icon" v-if="icon !== null" class="icon icon--xs" aria-hidden="true" />
    <span>{{ text }}</span>
  </span>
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

.icon--xs {
  width: 12px;
  height: 12px;
  stroke-width: 2.5;
}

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
