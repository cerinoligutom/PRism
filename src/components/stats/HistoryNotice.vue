<script setup lang="ts">
import { computed } from "vue";

import type { HistoryStatus, SyncProblem, WorkSpan } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismCallout from "@/components/ui/PRismCallout.vue";
import PRismProgress from "@/components/ui/PRismProgress.vue";
import { formatNumber } from "@/lib/format";
import { SYNC_PROBLEMS } from "@/lib/syncProblems";
import {
  historyCovered,
  historyProblem,
  historyProgress,
  knownSince,
} from "@/lib/workStats";

const props = withDefaults(
  defineProps<{
    statuses: readonly HistoryStatus[];
    accountId: number | null;
    span: WorkSpan;
    suppressProblem?: boolean;
  }>(),
  { suppressProblem: false },
);

const emit = defineEmits<{
  (event: "retry"): void;
}>();

const HISTORY_PROBLEM_TEXT: Record<SyncProblem, string> = {
  offline: "You're offline, so these numbers may be out of date.",
  outage: "GitHub has a problem, so these numbers may be out of date.",
  rate_limited:
    "GitHub is limiting requests, so some of your past pull requests may be missing. Try again in a while.",
  signed_out:
    "GitHub doesn't accept your sign-in any more, so these numbers may be out of date.",
  keychain: "PRism can't read its saved sign-ins, so these numbers may be out of date.",
  unexpected: "Something went wrong, so these numbers may be out of date.",
};

const covered = computed(() =>
  historyCovered(knownSince(props.statuses, props.accountId), props.span),
);
const progress = computed(() => historyProgress(props.statuses, props.accountId));
const problem = computed(() => historyProblem(props.statuses, props.accountId));
const showLoading = computed(() => progress.value.loading && !covered.value);
const showProblem = computed(
  () =>
    !progress.value.loading &&
    problem.value !== null &&
    !props.suppressProblem,
);
const look = computed(() =>
  problem.value === null ? null : SYNC_PROBLEMS[problem.value],
);
const loadingText = computed(() => {
  if (progress.value.total > 0) {
    return `Loading your past pull requests: ${formatNumber(progress.value.done)} of ${formatNumber(progress.value.total)}`;
  }
  return "Looking for your past pull requests";
});
</script>

<template>
  <div v-if="showLoading" class="history-notice history-notice--loading">
    <span class="history-notice__text">{{ loadingText }}</span>
    <PRismProgress
      class="history-notice__progress"
      :value="progress.done"
      :max="progress.total"
      label="Loading your past pull requests"
    />
  </div>
  <PRismCallout
    v-else-if="showProblem && problem !== null && look !== null"
    class="history-notice"
    :variant="look.tone"
    :icon="look.icon"
  >
    {{ HISTORY_PROBLEM_TEXT[problem] }}
    <template #actions>
      <PRismButton v-if="problem === 'signed_out'" size="sm" to="/settings/accounts">
        Sign in again
      </PRismButton>
      <PRismButton v-else size="sm" @click="emit('retry')">Try again</PRismButton>
    </template>
  </PRismCallout>
</template>

<style scoped>
.history-notice {
  margin-bottom: 10px;
}

.history-notice--loading {
  display: flex;
  align-items: center;
  gap: 12px;
  min-height: 28px;
  font-size: var(--fs-11);
  color: var(--text-mute);
}

.history-notice__text {
  min-width: 0;
}

.history-notice__progress {
  flex: none;
  width: 160px;
}
</style>
