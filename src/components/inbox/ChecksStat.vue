<script setup lang="ts">
import { computed, type Component } from "vue";
import { Check, LoaderCircle, X } from "@lucide/vue";

import type { CheckCounts } from "@/api/types";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";

const props = withDefaults(
  defineProps<{
    checks: CheckCounts;
    /** Tooltips mount only while the row is hovered or focused. */
    active?: boolean;
  }>(),
  { active: false },
);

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

const tooltipText = computed<string>(() => {
  switch (props.checks.state) {
    case "passed":
      return `${props.checks.passed} of ${props.checks.total} passed`;
    case "failed":
      return `${props.checks.failed} of ${props.checks.total} failed`;
    case "running":
      return `${finished.value} of ${props.checks.total} finished`;
    default:
      return "No checks";
  }
});
</script>

<template>
  <template v-if="props.checks.state === 'none'">
    <PRismTooltip v-if="props.active" :text="tooltipText" :as-child="true">
      <span class="checks none" role="img" aria-label="No checks">-</span>
    </PRismTooltip>
    <span v-else class="checks none" role="img" aria-label="No checks">-</span>
  </template>
  <template v-else>
    <PRismTooltip v-if="props.active" :text="tooltipText" :as-child="true">
      <span
        class="checks"
        :class="`checks--${props.checks.state}`"
        role="img"
        :aria-label="label"
      >
        <component :is="icon" v-if="icon !== null" class="icon icon--xs" aria-hidden="true" />
        <span>{{ text }}</span>
      </span>
    </PRismTooltip>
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
