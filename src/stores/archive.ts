import { defineStore } from "pinia";
import { computed, ref, shallowRef } from "vue";

import { backend } from "@/api";
import type { PullRequestKey, Row } from "@/api/types";
import { keyText, sameKey } from "@/lib/keys";
import { pullRequestsText } from "@/lib/names";
import { useToastStore } from "@/stores/toast";

interface TakenOutRow {
  readonly row: Row;
  readonly index: number;
}

export const useArchiveStore = defineStore("archive", () => {
  const rows = shallowRef<Row[]>([]);
  const loaded = ref(false);
  const loading = ref(false);
  const started = ref(false);
  const toast = useToastStore();

  let stopListener: (() => void) | null = null;
  let inFlight = false;
  let pendingRefresh = false;
  const takenOut = new Map<string, TakenOutRow>();

  const sortedRows = computed<readonly Row[]>(() =>
    rows.value.slice().sort((a, b) => (b.archived_at ?? 0) - (a.archived_at ?? 0)),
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
          const next = await backend.getArchive();
          rows.value = next;
          loaded.value = true;
        } catch {
          toast.show("Couldn't load the archive.", { variant: "danger" });
        }
      } while (pendingRefresh && started.value);
    } finally {
      inFlight = false;
      loading.value = false;
    }
  }

  function start(): void {
    if (started.value) return;
    started.value = true;
    stopListener = backend.on("inbox-changed", () => {
      void refresh();
    });
    void refresh();
  }

  function stop(): void {
    started.value = false;
    pendingRefresh = false;
    stopListener?.();
    stopListener = null;
  }

  async function takeOut(keys: readonly PullRequestKey[]): Promise<boolean> {
    if (keys.length === 0) return true;
    const before = rows.value;
    const message = `Took ${pullRequestsText(keys, before)} out of the archive`;
    const removed: Array<{ key: string; entry: TakenOutRow }> = [];
    const remaining: Row[] = [];
    rows.value.forEach((row, index) => {
      const key = keys.find((item) => sameKey(item, row.key));
      if (key === undefined) {
        remaining.push(row);
      } else {
        const id = keyText(row.key);
        const entry: TakenOutRow = { row, index };
        takenOut.set(id, entry);
        removed.push({ key: id, entry });
      }
    });
    rows.value = remaining;
    try {
      await backend.unarchive(keys);
    } catch {
      rows.value = before;
      for (const item of removed) takenOut.delete(item.key);
      toast.show("Couldn't take it out of the archive.", { variant: "danger" });
      return false;
    }
    toast.show(message, {
      variant: "success",
      action: {
        label: "Undo",
        run: () => {
          void putBack(keys);
        },
      },
    });
    return true;
  }

  async function putBack(keys: readonly PullRequestKey[]): Promise<boolean> {
    if (keys.length === 0) return true;
    const before = rows.value;
    const entries: Array<{ key: string; entry: TakenOutRow }> = [];
    for (const key of keys) {
      const id = keyText(key);
      const entry = takenOut.get(id);
      if (entry !== undefined) entries.push({ key: id, entry });
    }
    let next = rows.value.slice();
    entries
      .slice()
      .sort((a, b) => a.entry.index - b.entry.index)
      .forEach(({ entry }) => {
        const index = Math.min(entry.index, next.length);
        next.splice(index, 0, entry.row);
      });
    rows.value = next;
    try {
      await backend.archive(keys);
    } catch {
      rows.value = before;
      toast.show("Couldn't undo.", { variant: "danger" });
      return false;
    }
    for (const item of entries) takenOut.delete(item.key);
    return true;
  }

  return {
    rows,
    sortedRows,
    loaded,
    loading,
    start,
    stop,
    refresh,
    takeOut,
    putBack,
  };
});
