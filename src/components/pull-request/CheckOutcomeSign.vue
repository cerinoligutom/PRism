<script setup lang="ts">
import type { CheckOutcome, CheckState } from "@/api/types";
import PRismCheckSign from "@/components/ui/PRismCheckSign.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { checkTip } from "@/lib/tips";

const props = defineProps<{ outcome: CheckOutcome }>();

const SIGNS: Record<CheckOutcome, CheckState | "skipped"> = {
  failed: "failed",
  action_required: "failed",
  cancelled: "failed",
  running: "running",
  queued: "none",
  passed: "passed",
  neutral: "skipped",
  skipped: "skipped",
};
</script>

<template>
  <PRismTooltip v-bind="checkTip(props.outcome)" side="left" :as-child="true">
    <PRismCheckSign :state="SIGNS[props.outcome]" :size="14" />
  </PRismTooltip>
</template>
