<script setup lang="ts">
import { computed } from "vue";

import type { Row } from "@/api/types";
import WaitingSign from "@/components/signals/WaitingSign.vue";
import PRismAge from "@/components/ui/PRismAge.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { waitingText } from "@/lib/signals";
import { WAITING_TIP } from "@/lib/tips";

const props = withDefaults(
  defineProps<{
    row: Row;
    now: number;
    wrap?: boolean;
    active?: boolean;
  }>(),
  { wrap: false, active: false },
);

const text = computed(() => waitingText(props.row));
</script>

<template>
  <div v-if="text !== null" class="waiting" :class="{ 'waiting--wrap': props.wrap }">
    <PRismTooltip v-bind="WAITING_TIP" side="left" :disabled="!props.active" :as-child="true">
      <WaitingSign class="waiting__hourglass" />
    </PRismTooltip>
    <div class="waiting__body">
      <span class="waiting__text">{{ text.before }}</span>
      <template v-if="text.at !== null">
        {{ " " }}<PRismAge
          class="waiting__time"
          :at="text.at"
          :now="props.now"
          :active="props.active"
        />
        <span v-if="text.after !== ''" class="waiting__text waiting__rest">
          &middot; {{ text.after }}
        </span>
      </template>
    </div>
  </div>
</template>

<style scoped>
.waiting {
  display: flex;
  align-items: center;
  gap: 9px;
  height: 23px;
  min-width: 0;
  padding-left: 1px;
  font-size: var(--fs-12);
  font-variant-numeric: tabular-nums;
  color: var(--text-faint);
}

.waiting__body {
  display: flex;
  align-items: center;
  flex: 1 1 0;
  gap: 7px;
  min-width: 0;
}

.waiting__text {
  flex: 0 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.waiting__time {
  flex: none;
  font-size: var(--fs-10);
}

/* What follows is cut off first. */
.waiting__rest {
  flex: 1 1 0;
  margin-left: -3px;
}

.waiting--wrap {
  align-items: flex-start;
  gap: 13px;
  height: auto;
  min-height: 23px;
  padding-left: 3px;
}

.waiting--wrap .waiting__hourglass {
  margin-top: 4px;
}

.waiting--wrap .waiting__body {
  display: block;
  line-height: 22px;
}

.waiting--wrap .waiting__text {
  white-space: normal;
}

.waiting--wrap .waiting__time {
  margin: 0 3px;
}

.waiting--wrap .waiting__rest {
  margin: 0;
}
</style>
