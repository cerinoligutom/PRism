<script setup lang="ts">
import { computed } from "vue";
import { Clock } from "@lucide/vue";

import PRismTipText from "@/components/ui/PRismTipText.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatExactTime, formatRelativeAgo, formatShortTime } from "@/lib/format";
import { isOld } from "@/lib/signals";

const props = withDefaults(
  defineProps<{
    at: number;
    now: number;
    ago?: boolean;
    active?: boolean;
    over?: boolean;
  }>(),
  { ago: false, active: false, over: false },
);

const old = computed(() => !props.over && isOld(props.at, props.now));
const text = computed(() =>
  props.ago ? formatRelativeAgo(props.at, props.now) : formatShortTime(props.at, props.now),
);
const exact = computed(() => formatExactTime(props.at));
</script>

<template>
  <span class="age" :class="{ 'age--old': old, 'age--sentence': props.ago }">
    <PRismTooltip :disabled="!props.active" :as-child="true">
      <span class="age__inner">
        <Clock v-if="old" class="age__clock" aria-hidden="true" />
        <span class="age__text">{{ text }}</span>
        <span v-if="old" class="sr-only">, more than a week</span>
      </span>
      <template #content>
        <PRismTipText :text="exact" :note="old ? 'More than a week ago' : null" />
      </template>
    </PRismTooltip>
  </span>
</template>

<style scoped>
.age {
  display: inline-flex;
  font: inherit;
  font-variant-numeric: tabular-nums;
  font-weight: 500;
  color: var(--text-faint);
  white-space: nowrap;
}

.age--sentence {
  display: inline;
  font-weight: inherit;
}

.age--old {
  color: var(--warning);
  font-weight: 700;
}

.age__inner {
  display: inline-flex;
  align-items: center;
  gap: 3px;
}

.age--sentence .age__inner {
  display: inline;
}

.age__clock {
  flex: none;
  width: 11px;
  height: 11px;
  stroke-width: 3;
  color: var(--warning-mark);
}

.age--sentence .age__clock {
  display: inline-block;
  margin: 0 4px 0 2px;
  vertical-align: -1px;
}
</style>
