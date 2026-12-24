import { backend } from "@/api";
import type { PullRequestKey } from "@/api/types";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { sameKey } from "@/lib/keys";
import { useArchiveStore } from "@/stores/archive";
import { useInboxStore } from "@/stores/inbox";
import { useToastStore } from "@/stores/toast";

export function useRowActions() {
  const inbox = useInboxStore();
  const archive = useArchiveStore();
  const toast = useToastStore();
  const { current, open, close } = useOpenPullRequest();

  function openRow(key: PullRequestKey): void {
    void open(key);
  }

  function openAsk(key: PullRequestKey, askKey: string): void {
    void open(key, askKey);
  }

  async function openUrl(url: string): Promise<void> {
    try {
      await backend.openUrl(url);
    } catch {
      toast.show("Couldn't open the link.", { variant: "danger" });
    }
  }

  async function archiveRow(key: PullRequestKey): Promise<void> {
    const active = current.value?.key ?? null;
    const ok = await inbox.archive([key]);
    if (ok && active !== null && sameKey(active, key)) await close();
  }

  async function takeOutRow(key: PullRequestKey): Promise<void> {
    const active = current.value?.key ?? null;
    const ok = await archive.takeOut([key]);
    if (ok && active !== null && sameKey(active, key)) await close();
  }

  return { openRow, openAsk, openUrl, archiveRow, takeOutRow };
}
