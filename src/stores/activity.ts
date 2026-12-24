import { defineStore } from "pinia";
import { computed, ref } from "vue";

import { backend } from "@/api";
import type { ActivityItem } from "@/api/types";
import {
  activityItemKey,
  sortActivity,
  type ActivityFilter,
} from "@/lib/activity";
import { useAccountsStore } from "@/stores/accounts";
import { useToastStore } from "@/stores/toast";

const FILTER_KEY = "prism:activity:filter";

function readFilter(): ActivityFilter {
  if (typeof window === "undefined") return "all";
  try {
    return window.localStorage.getItem(FILTER_KEY) === "needs_you"
      ? "needs_you"
      : "all";
  } catch {
    return "all";
  }
}

function writeFilter(filter: ActivityFilter): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(FILTER_KEY, filter);
  } catch {
    // Storage may be off; the choice still holds for this session.
  }
}

export const useActivityStore = defineStore("activity", () => {
  const items = ref<readonly ActivityItem[]>([]);
  const loaded = ref(false);
  const loading = ref(false);
  const filter = ref<ActivityFilter>(readFilter());
  const accounts = useAccountsStore();
  const toast = useToastStore();

  let inFlight = false;
  let pendingRefresh = false;
  let stopListener: (() => void) | null = null;

  const newCount = computed<number>(
    () => items.value.filter((item) => item.state === "new").length,
  );

  async function refresh(): Promise<void> {
    if (inFlight) {
      pendingRefresh = true;
      return;
    }
    inFlight = true;
    if (!loaded.value) loading.value = true;
    try {
      do {
        pendingRefresh = false;
        try {
          const next = await backend.getActivity();
          items.value = sortActivity(next);
          loaded.value = true;
        } catch {
          pendingRefresh = false;
          toast.show("Couldn't load activity.", { variant: "danger" });
        }
      } while (pendingRefresh);
    } finally {
      inFlight = false;
      loading.value = false;
    }
  }

  function start(): void {
    if (stopListener === null) {
      stopListener = backend.on("inbox-changed", () => {
        void refresh();
      });
    }
    void refresh();
  }

  function stop(): void {
    stopListener?.();
    stopListener = null;
  }

  function setFilter(next: ActivityFilter): void {
    filter.value = next;
    writeFilter(next);
  }

  async function markSeen(item: ActivityItem): Promise<boolean> {
    if (item.state !== "new") return true;
    const before = items.value;
    const target = activityItemKey(item);
    items.value = items.value.map((entry) =>
      activityItemKey(entry) === target && entry.state === "new"
        ? { ...entry, state: "seen" }
        : entry,
    );
    try {
      await backend.markSeen(item.pull_request, [item.ask.key]);
      return true;
    } catch {
      items.value = before;
      toast.show("Couldn't mark it as seen.", { variant: "danger" });
      return false;
    }
  }

  async function markAllSeen(): Promise<boolean> {
    const before = items.value;
    const scope = accounts.selectedId;
    const targeted = (item: ActivityItem): boolean =>
      scope === null || item.pull_request.account_id === scope;
    if (!before.some((item) => item.state === "new" && targeted(item))) return true;
    items.value = before.map((item) =>
      item.state === "new" && targeted(item) ? { ...item, state: "seen" } : item,
    );
    try {
      await backend.markAllSeen(scope);
      return true;
    } catch {
      items.value = before;
      toast.show("Couldn't mark everything as seen.", { variant: "danger" });
      return false;
    }
  }

  return {
    items,
    loaded,
    loading,
    filter,
    newCount,
    refresh,
    start,
    stop,
    setFilter,
    markSeen,
    markAllSeen,
  };
});
