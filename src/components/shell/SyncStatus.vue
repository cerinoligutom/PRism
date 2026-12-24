<script setup lang="ts">
import { computed } from "vue";
import { useRouter } from "vue-router";
import { RefreshCw } from "@lucide/vue";

import type { SyncProblem } from "@/api/types";
import { useNowEverySecond } from "@/composables/useNowSeconds";
import { formatShortTime } from "@/lib/format";
import { useSyncStore } from "@/stores/sync";

const sync = useSyncStore();
const now = useNowEverySecond();
const router = useRouter();

const PROBLEM_WORDS: Record<SyncProblem, string> = {
  signed_out: "Signed out",
  offline: "Offline",
  outage: "GitHub is down",
  rate_limited: "Rate limited",
  keychain: "Can't read the sign-in",
  unexpected: "Sync failed",
};

function syncedLabel(lastSyncedAt: number, nowS: number): string {
  const elapsed = Math.max(0, nowS - lastSyncedAt);
  if (elapsed < 5) return "Synced now";
  if (elapsed < 60) return `Synced ${elapsed}s ago`;
  return `Synced ${formatShortTime(lastSyncedAt, nowS)} ago`;
}

const label = computed<string>(() => {
  if (sync.statuses.length === 0) return "Not signed in";
  const problem = sync.mainProblem;
  if (problem !== null) return PROBLEM_WORDS[problem.problem];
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

const busy = computed<boolean>(() => {
  if (sync.statuses.length === 0) return false;
  if (sync.mainProblem !== null) return false;
  if (sync.statuses.some((status) => status.progress !== null)) return true;
  return sync.statuses.some((status) => status.phase === "syncing");
});

function onClick(): void {
  if (sync.mainProblem?.problem === "signed_out") void router.push("/settings/accounts");
  else void sync.syncNow();
}
</script>

<template>
  <button
    type="button"
    class="sync"
    :class="{ 'sync--busy': busy }"
    @click="onClick"
  >
    <RefreshCw class="sync__icon icon icon--sm" aria-hidden="true" />
    <span class="sync__text">{{ label }}</span>
  </button>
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

.sync__icon {
  color: var(--text-faint);
}

.sync--busy .sync__icon {
  animation: sync-spin 1.1s linear infinite;
}

.sync__text {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

@keyframes sync-spin {
  to {
    transform: rotate(360deg);
  }
}

@media (prefers-reduced-motion: reduce) {
  .sync--busy .sync__icon {
    animation: none;
  }
}
</style>
