<script setup lang="ts">
import { computed } from "vue";
import { useRouter } from "vue-router";
import { RefreshCw } from "@lucide/vue";

import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { useNowEverySecond } from "@/composables/useNowSeconds";
import { formatShortTime } from "@/lib/format";
import { SYNC_PROBLEMS } from "@/lib/syncProblems";
import { useSyncStore } from "@/stores/sync";

const sync = useSyncStore();
const now = useNowEverySecond();
const router = useRouter();

function syncedLabel(lastSyncedAt: number, nowS: number): string {
  const elapsed = Math.max(0, nowS - lastSyncedAt);
  if (elapsed < 5) return "Synced now";
  if (elapsed < 60) return `Synced ${elapsed}s ago`;
  return `Synced ${formatShortTime(lastSyncedAt, nowS)} ago`;
}

const label = computed<string>(() => {
  if (sync.statuses.length === 0) return "Not signed in";
  const problem = sync.mainProblem;
  if (problem !== null) return SYNC_PROBLEMS[problem.problem].word;
  const loading = sync.statuses.find((status) => status.progress !== null);
  if (loading?.progress != null) {
    return `Loading ${loading.progress.done} of ${loading.progress.total}`;
  }
  if (sync.statuses.some((status) => status.phase === "syncing")) return "Syncing";
  const latest = sync.statuses.reduce<number | null>((best, status) => {
    if (status.last_synced_at === null) return best;
    return best === null ? status.last_synced_at : Math.max(best, status.last_synced_at);
  }, null);
  if (latest === null) return "Not synced yet";
  return syncedLabel(latest, now.value);
});

const busy = computed<boolean>(() =>
  sync.statuses.some((status) => status.phase === "syncing"),
);

const problem = computed(() => sync.mainProblem?.problem ?? null);
const look = computed(() =>
  problem.value === null ? null : SYNC_PROBLEMS[problem.value],
);
const icon = computed(() =>
  busy.value ? RefreshCw : (look.value?.icon ?? RefreshCw),
);
const toneClass = computed<string | null>(() =>
  look.value === null ? null : `sync__icon--${look.value.tone}`,
);
const tooltip = computed<string>(() =>
  problem.value === "signed_out" ? "Sign in again" : "Sync now",
);

function onClick(): void {
  if (problem.value === "signed_out") void router.push("/settings/accounts");
  else void sync.syncNow();
}
</script>

<template>
  <PRismTooltip :text="tooltip" :as-child="true">
    <button
      type="button"
      class="sync"
      :class="{ 'sync--problem': look !== null }"
      @click="onClick"
    >
      <component
        :is="icon"
        class="sync__icon icon"
        :class="[toneClass, { 'icon--spin': busy }]"
        aria-hidden="true"
      />
      <span class="sync__text">{{ label }}</span>
    </button>
  </PRismTooltip>
</template>

<style scoped>
.sync {
  display: flex;
  align-items: center;
  gap: 9px;
  height: 30px;
  padding: 0 8px;
  width: 100%;
  border: 0;
  border-radius: var(--r-2);
  background: none;
  font-family: var(--font-sans);
  font-size: var(--fs-11);
  color: var(--text-faint);
  text-align: left;
  cursor: pointer;
}

.sync:hover {
  background: var(--bg-3);
  color: var(--text-mute);
}

.sync--problem {
  color: var(--text-mute);
}

.sync__icon {
  color: var(--text-faint);
}

.sync__icon--warning {
  color: var(--warning);
}

.sync__icon--danger {
  color: var(--danger);
}

.sync__text {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
