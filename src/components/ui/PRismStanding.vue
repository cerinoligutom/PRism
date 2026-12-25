<script setup lang="ts">
import { computed } from "vue";

import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatShortTime } from "@/lib/format";
import { standingText, type Standing } from "@/lib/signals";
import { standingTip } from "@/lib/tips";

const props = withDefaults(
  defineProps<{
    standing: Standing;
    now: number;
    size?: "row" | "pane";
    /** Has its tooltip. Rows turn it on under the pointer only. */
    active?: boolean;
    /** To the left it leaves a title above the label uncovered. */
    tipSide?: "top" | "left";
  }>(),
  { size: "row", active: false, tipSide: "top" },
);

const label = computed(() => standingText(props.standing));
const time = computed<string | null>(() =>
  props.standing.at === null ? null : formatShortTime(props.standing.at, props.now),
);
</script>

<template>
  <PRismTooltip
    v-bind="standingTip(props.standing)"
    :side="props.tipSide"
    :disabled="!props.active"
    :as-child="true"
  >
    <span
      class="standing"
      :class="[
        `tone--${props.standing.tone}`,
        `standing--${props.size}`,
        { 'standing--solid': props.standing.kind === 'ready_to_merge' },
      ]"
    >
      <span aria-hidden="true">{{ props.standing.word }}</span>
      <span v-if="time !== null" class="standing__time" aria-hidden="true">{{ time }}</span>
      <span class="sr-only">{{ label }}</span>
    </span>
  </PRismTooltip>
</template>

<style scoped>
.standing {
  display: inline-flex;
  align-items: center;
  flex: none;
  gap: 5px;
  height: 17px;
  padding: 0 6px;
  border-radius: 4px;
  background: var(--tone-bg);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  font-weight: 600;
  line-height: 17px;
  color: var(--tone-text);
  white-space: nowrap;
}

.standing__time {
  font-weight: 500;
  opacity: 0.85;
}

.standing--solid {
  background: var(--tone-text);
  color: var(--tone-on);
}

.standing--pane {
  height: 24px;
  padding: 0 9px;
  border-radius: var(--r-2);
  font-size: var(--fs-11);
}
</style>
