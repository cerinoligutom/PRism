import { defineStore } from "pinia";
import { computed, ref, shallowRef } from "vue";

import { backend } from "@/api";
import type { Inbox, PullRequestKey, Row } from "@/api/types";
import { pullRequestsText } from "@/lib/names";
import { useToastStore } from "@/stores/toast";

function emptyInbox(): Inbox {
  return { revision: 0, rows: [], new_count: 0 };
}

export const useInboxStore = defineStore("inbox", () => {
  const inbox = shallowRef<Inbox>(emptyInbox());
  const announcedRevision = ref(0);
  const loaded = ref(false);
  const loading = ref(false);
  const started = ref(false);
  const toast = useToastStore();

  let inFlight = false;
  let pendingRefresh = false;

  const rows = computed<readonly Row[]>(() => inbox.value.rows);
  const newCount = computed<number>(() => inbox.value.new_count);
  const current = computed<boolean>(
    () => loaded.value && inbox.value.revision >= announcedRevision.value,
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
          const next = await backend.getInbox();
          if (next.revision >= inbox.value.revision) {
            inbox.value = next;
            loaded.value = true;
          }
        } catch {
          toast.show("Couldn't load the inbox.", { variant: "danger" });
        }
      } while (pendingRefresh);
    } finally {
      inFlight = false;
      loading.value = false;
    }
  }

  function start(): Promise<void> {
    if (started.value) return Promise.resolve();
    started.value = true;
    backend.on("inbox-changed", (payload) => {
      announcedRevision.value = Math.max(announcedRevision.value, payload.revision);
      void refresh();
    });
    return refresh();
  }

  async function markSeen(key: PullRequestKey, asks: readonly string[]): Promise<boolean> {
    if (asks.length === 0) return true;
    try {
      await backend.markSeen(key, asks);
      return true;
    } catch {
      toast.show("Couldn't mark it as seen.", { variant: "danger" });
      return false;
    }
  }

  async function markDone(key: PullRequestKey, asks: readonly string[]): Promise<boolean> {
    if (asks.length === 0) return true;
    const message = `Marked as done in ${pullRequestsText([key], inbox.value.rows)}`;
    try {
      await backend.markDone(key, asks);
    } catch {
      toast.show("Couldn't mark it as done.", { variant: "danger" });
      return false;
    }
    toast.show(message, {
      variant: "success",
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
    try {
      await backend.undoDone(key, asks);
      return true;
    } catch {
      toast.show("Couldn't undo.", { variant: "danger" });
      return false;
    }
  }

  async function archive(keys: readonly PullRequestKey[]): Promise<boolean> {
    if (keys.length === 0) return true;
    const message = `Archived ${pullRequestsText(keys, inbox.value.rows)}`;
    try {
      await backend.archive(keys);
    } catch {
      toast.show("Couldn't archive.", { variant: "danger" });
      return false;
    }
    toast.show(message, {
      variant: "success",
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
    try {
      await backend.unarchive(keys);
      return true;
    } catch {
      toast.show("Couldn't unarchive.", { variant: "danger" });
      return false;
    }
  }

  return {
    inbox,
    announcedRevision,
    rows,
    newCount,
    current,
    loaded,
    loading,
    start,
    refresh,
    markSeen,
    markDone,
    undoDone,
    archive,
    unarchive,
  };
});
