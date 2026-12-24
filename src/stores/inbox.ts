import { defineStore } from "pinia";
import { computed, ref, toRaw } from "vue";

import { backend } from "@/api";
import type { Ask, AskKind, Inbox, PullRequestKey, Row, Section } from "@/api/types";
import { keyText, sameKey } from "@/lib/keys";
import { useToastStore } from "@/stores/toast";

const CONVERSATION_KINDS: ReadonlySet<AskKind> = new Set([
  "mention",
  "reply",
  "thread",
  "comment",
  "follow_up",
]);

interface RemovedAsk {
  readonly ask: Ask;
  readonly index: number;
}

interface ArchivedRow {
  readonly row: Row;
  readonly index: number;
}

function askKeyText(key: PullRequestKey, askKey: string): string {
  return `${keyText(key)}:${askKey}`;
}

function countNew(rows: readonly Row[]): number {
  return rows.filter((row) => row.is_new && !row.is_duplicate).length;
}

function emptyInbox(): Inbox {
  return { revision: 0, rows: [], new_count: 0 };
}

function clone<T>(value: T): T {
  return structuredClone(toRaw(value));
}

export const useInboxStore = defineStore("inbox", () => {
  const inbox = ref<Inbox>(emptyInbox());
  const loaded = ref(false);
  const loading = ref(false);
  const started = ref(false);
  const toast = useToastStore();

  let inFlight = false;
  let pendingRefresh = false;
  const doneRemoved = new Map<string, RemovedAsk>();
  const sectionBeforeDone = new Map<string, Section | null>();
  const archivedRows = new Map<string, ArchivedRow>();

  const rows = computed<readonly Row[]>(() => inbox.value.rows);
  const newCount = computed<number>(() => inbox.value.new_count);

  function snapshot(): Inbox {
    return clone(inbox.value);
  }

  function restore(snapshotValue: Inbox): void {
    inbox.value = snapshotValue;
  }

  function applyRows(nextRows: Row[]): void {
    inbox.value = {
      ...inbox.value,
      rows: nextRows,
      new_count: countNew(nextRows),
    };
  }

  function cloneRows(): Row[] {
    return clone(inbox.value.rows);
  }

  function findRowIndex(nextRows: readonly Row[], key: PullRequestKey): number {
    return nextRows.findIndex((row) => sameKey(row.key, key));
  }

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
          const next = await backend.getInbox();
          if (next.revision >= inbox.value.revision) {
            inbox.value = next;
            loaded.value = true;
          }
        } catch {
          pendingRefresh = false;
          toast.show("Couldn't load the inbox.", { variant: "danger" });
        }
      } while (pendingRefresh);
    } finally {
      inFlight = false;
      loading.value = false;
    }
  }

  function start(): void {
    if (started.value) return;
    started.value = true;
    backend.on("inbox-changed", () => {
      void refresh();
    });
    void refresh();
  }

  async function markSeen(key: PullRequestKey, asks: readonly string[]): Promise<boolean> {
    if (asks.length === 0) return true;
    const before = snapshot();
    const wanted = new Set(asks);
    const nextRows = cloneRows();
    const index = findRowIndex(nextRows, key);
    if (index >= 0) {
      const row = nextRows[index];
      if (row !== undefined) {
        row.asks = row.asks.map((ask) =>
          wanted.has(ask.key) ? { ...ask, is_new: false } : ask,
        );
        row.is_new = row.asks.some((ask) => ask.is_new);
      }
      applyRows(nextRows);
    }
    try {
      await backend.markSeen(key, asks);
      return true;
    } catch {
      restore(before);
      toast.show("Couldn't mark it as seen.", { variant: "danger" });
      return false;
    }
  }

  async function markAllSeen(): Promise<boolean> {
    const before = snapshot();
    const nextRows = cloneRows().map((row) => ({
      ...row,
      is_new: false,
      asks: row.asks.map((ask) => ({ ...ask, is_new: false })),
    }));
    applyRows(nextRows);
    try {
      await backend.markAllSeen();
      return true;
    } catch {
      restore(before);
      toast.show("Couldn't mark everything as seen.", { variant: "danger" });
      return false;
    }
  }

  async function markDone(key: PullRequestKey, asks: readonly string[]): Promise<boolean> {
    if (asks.length === 0) return true;
    const before = snapshot();
    const wanted = new Set(asks);
    const nextRows = cloneRows();
    const index = findRowIndex(nextRows, key);
    const added: string[] = [];
    let addedSection = false;
    if (index >= 0) {
      const row = nextRows[index];
      if (row !== undefined) {
        const kept: Ask[] = [];
        row.asks.forEach((ask, position) => {
          if (wanted.has(ask.key) && CONVERSATION_KINDS.has(ask.kind)) {
            const mapKey = askKeyText(key, ask.key);
            doneRemoved.set(mapKey, { ask: clone(ask), index: position });
            added.push(mapKey);
          } else {
            kept.push(ask);
          }
        });
        row.asks = kept;
        row.is_new = row.asks.some((ask) => ask.is_new);
        if (row.section === "needs_reply" && row.asks.length === 0) {
          sectionBeforeDone.set(keyText(key), row.section);
          addedSection = true;
          row.section = row.is_yours ? "waiting" : null;
        }
      }
      applyRows(nextRows);
    }
    try {
      await backend.markDone(key, asks);
    } catch {
      restore(before);
      for (const mapKey of added) doneRemoved.delete(mapKey);
      if (addedSection) sectionBeforeDone.delete(keyText(key));
      toast.show("Couldn't mark it as done.", { variant: "danger" });
      return false;
    }
    toast.show("Marked as done", {
      action: {
        label: "Undo",
        run: () => {
          void undoDone(key, asks);
        },
      },
    });
    return true;
  }

  async function undoDone(key: PullRequestKey, asks: readonly string[]): Promise<boolean> {
    if (asks.length === 0) return true;
    const before = snapshot();
    const nextRows = cloneRows();
    const index = findRowIndex(nextRows, key);
    const restoredEntries: Array<{ mapKey: string; entry: RemovedAsk }> = [];
    let restoredSection: Section | null | undefined = undefined;
    if (index >= 0) {
      const row = nextRows[index];
      if (row !== undefined) {
        for (const askKey of asks) {
          const mapKey = askKeyText(key, askKey);
          const entry = doneRemoved.get(mapKey);
          if (entry === undefined) continue;
          doneRemoved.delete(mapKey);
          restoredEntries.push({ mapKey, entry });
          const position = Math.min(entry.index, row.asks.length);
          row.asks.splice(position, 0, clone(entry.ask));
        }
        if (restoredEntries.length > 0) {
          const previous = sectionBeforeDone.get(keyText(key));
          if (previous !== undefined) {
            restoredSection = previous;
            sectionBeforeDone.delete(keyText(key));
            row.section = restoredSection;
          }
          row.is_new = row.asks.some((ask) => ask.is_new);
          applyRows(nextRows);
        }
      }
    }
    try {
      await backend.undoDone(key, asks);
      return true;
    } catch {
      restore(before);
      for (const item of restoredEntries) doneRemoved.set(item.mapKey, item.entry);
      if (restoredSection !== undefined) sectionBeforeDone.set(keyText(key), restoredSection);
      toast.show("Couldn't undo.", { variant: "danger" });
      return false;
    }
  }

  async function archive(keys: readonly PullRequestKey[]): Promise<boolean> {
    if (keys.length === 0) return true;
    const before = snapshot();
    const nextRows = cloneRows();
    const saved: Array<{ mapKey: string; archived: ArchivedRow }> = [];
    keys.forEach((key) => {
      const index = findRowIndex(nextRows, key);
      if (index < 0) return;
      const [row] = nextRows.splice(index, 1);
      if (row === undefined) return;
      const mapKey = keyText(key);
      const entry: ArchivedRow = { row, index };
      archivedRows.set(mapKey, entry);
      saved.push({ mapKey, archived: entry });
    });
    if (saved.length > 0) applyRows(nextRows);
    try {
      await backend.archive(keys);
    } catch {
      restore(before);
      for (const item of saved) archivedRows.delete(item.mapKey);
      toast.show("Couldn't archive.", { variant: "danger" });
      return false;
    }
    toast.show("Archived", {
      action: {
        label: "Undo",
        run: () => {
          void unarchive(keys);
        },
      },
    });
    return true;
  }

  async function unarchive(keys: readonly PullRequestKey[]): Promise<boolean> {
    if (keys.length === 0) return true;
    const before = snapshot();
    const nextRows = cloneRows();
    const removedEntries: Array<{ mapKey: string; archived: ArchivedRow }> = [];
    for (const key of keys) {
      const mapKey = keyText(key);
      const entry = archivedRows.get(mapKey);
      if (entry === undefined) continue;
      archivedRows.delete(mapKey);
      removedEntries.push({ mapKey, archived: entry });
      const position = Math.min(entry.index, nextRows.length);
      const restored = clone(entry.row);
      restored.archived_at = null;
      nextRows.splice(position, 0, restored);
    }
    if (removedEntries.length > 0) applyRows(nextRows);
    try {
      await backend.unarchive(keys);
      return true;
    } catch {
      restore(before);
      for (const item of removedEntries) archivedRows.set(item.mapKey, item.archived);
      toast.show("Couldn't unarchive.", { variant: "danger" });
      return false;
    }
  }

  return {
    inbox,
    rows,
    newCount,
    loaded,
    loading,
    start,
    refresh,
    markSeen,
    markAllSeen,
    markDone,
    undoDone,
    archive,
    unarchive,
  };
});
