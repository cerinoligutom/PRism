import { defineStore } from "pinia";
import { computed, ref } from "vue";

import { backend } from "@/api";
import type { SyncProblem, SyncStatus } from "@/api/types";
import { useToastStore } from "@/stores/toast";

/** Ordered by how much the person needs to act on it. */
export const PROBLEM_PRIORITY: readonly SyncProblem[] = [
  "signed_out",
  "offline",
  "outage",
  "rate_limited",
  "keychain",
  "unexpected",
];

export interface MainProblem {
  readonly problem: SyncProblem;
  readonly accountIds: readonly number[];
  readonly statuses: readonly SyncStatus[];
  readonly resetsAt: number | null;
}

function findMainProblem(statuses: readonly SyncStatus[]): MainProblem | null {
  for (const problem of PROBLEM_PRIORITY) {
    const matching = statuses.filter((status) => status.problem === problem);
    if (matching.length === 0) continue;
    const resetsAt =
      problem === "rate_limited"
        ? matching.reduce<number | null>((latest, status) => {
            const reset = status.budget?.resets_at ?? null;
            if (reset === null) return latest;
            return latest === null ? reset : Math.max(latest, reset);
          }, null)
        : null;
    return {
      problem,
      accountIds: matching.map((status) => status.account_id),
      statuses: matching,
      resetsAt,
    };
  }
  return null;
}

export const useSyncStore = defineStore("sync", () => {
  const statuses = ref<readonly SyncStatus[]>([]);
  const loaded = ref(false);
  const started = ref(false);
  const toast = useToastStore();

  const mainProblem = computed<MainProblem | null>(() => findMainProblem(statuses.value));

  const unreadable = computed<readonly string[]>(() =>
    statuses.value.flatMap((status) => status.unreadable),
  );

  async function load(): Promise<void> {
    try {
      statuses.value = await backend.getSyncStatus();
      loaded.value = true;
    } catch {
      toast.show("Couldn't load the sync status.", { variant: "danger" });
    }
  }

  function start(): void {
    if (started.value) return;
    started.value = true;
    backend.on("sync-changed", (next) => {
      statuses.value = next;
      loaded.value = true;
    });
    void load();
  }

  async function syncNow(): Promise<void> {
    try {
      await backend.syncNow();
    } catch {
      toast.show("Couldn't sync right now.", { variant: "danger" });
    }
  }

  return {
    statuses,
    loaded,
    mainProblem,
    unreadable,
    load,
    start,
    syncNow,
  };
});
