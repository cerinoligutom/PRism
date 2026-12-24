<script setup lang="ts">
import { computed } from "vue";

import type { Row } from "@/api/types";
import ChecksSignal from "@/components/signals/ChecksSignal.vue";
import ReviewersSignal from "@/components/signals/ReviewersSignal.vue";
import ThreadsSignal from "@/components/signals/ThreadsSignal.vue";
import { checksStarting } from "@/lib/signals";

const props = withDefaults(
  defineProps<{
    row: Row;
    now: number;
    active?: boolean;
  }>(),
  { active: false },
);

const startingChecks = computed(() => checksStarting(props.row));
</script>

<template>
  <div class="row__signals">
    <span><ThreadsSignal :threads="props.row.threads" :active="props.active" /></span>
    <span>
      <ReviewersSignal
        :reviewers="props.row.reviewers"
        :now="props.now"
        :active="props.active"
      />
    </span>
    <span>
      <ChecksSignal
        :checks="props.row.checks"
        :starting="startingChecks"
        :active="props.active"
      />
    </span>
  </div>
</template>

<style scoped>
.row__signals > span {
  display: flex;
  align-items: center;
  min-width: 0;
  height: 20px;
}

@container list (width < 780px) {
  .row__signals > span {
    height: 18px;
  }
}
</style>
