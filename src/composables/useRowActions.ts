import { backend } from "@/api";
import type { PullRequestKey } from "@/api/types";
import { useOpenPullRequest, type OpenPullRequestState } from "@/composables/useOpenPullRequest";
import { keyFromText, keyText, sameKey } from "@/lib/keys";
import { pageRowElements } from "@/lib/rowElements";
import { useArchiveStore } from "@/stores/archive";
import { useInboxStore } from "@/stores/inbox";
import { useToastStore } from "@/stores/toast";

interface NextRow {
  readonly key: PullRequestKey;
  readonly ask: string | null;
}

/** The next row about another pull request. Activity has several lines for one. */
function rowAfter(open: OpenPullRequestState): NextRow | null {
  const rows = pageRowElements();
  const isOpen = (row: HTMLElement): boolean => row.dataset.rowKey === keyText(open.key);
  const line = rows.findIndex((row) => isOpen(row) && row.dataset.rowAsk === open.ask);
  const index = line >= 0 ? line : rows.findIndex(isOpen);
  if (index < 0) return null;
  const next = rows.slice(index + 1).find((row) => !isOpen(row));
  if (next === undefined) return null;
  const nextKey = keyFromText(next.dataset.rowKey ?? "");
  if (nextKey === null) return null;
  const ask = next.dataset.rowAsk ?? "";
  return { key: nextKey, ask: ask.length > 0 ? ask : null };
}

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

  /**
   * Archives an inbox pull request, or takes an archived one out. When the
   * affected row is open in the pane, the next row in the list takes its
   * place, or the pane closes if there is none.
   */
  async function archiveRow(
    key: PullRequestKey,
    archivedHint?: boolean,
  ): Promise<boolean> {
    const inArchive = archive.rows.some((row) => sameKey(row.key, key));
    const inInbox = inbox.rows.some((row) => sameKey(row.key, key));
    const takeOut =
      archivedHint === true ? true : archivedHint === false ? false : inArchive;
    if (archivedHint === undefined && !inArchive && !inInbox) return false;

    const opened = current.value !== null && sameKey(current.value.key, key) ? current.value : null;
    const next = opened === null ? null : rowAfter(opened);

    const ok = takeOut
      ? await archive.takeOut([key])
      : await inbox.archive([key]);
    if (!ok) return false;

    if (
      opened !== null &&
      current.value !== null &&
      sameKey(current.value.key, key)
    ) {
      if (next !== null) await open(next.key, next.ask, { replace: true });
      else await close();
    }
    return true;
  }

  return { openRow, openAsk, openUrl, archiveRow };
}
