import { backend } from "@/api";
import type { PullRequestKey } from "@/api/types";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { keyFromText, keyText, sameKey } from "@/lib/keys";
import { useArchiveStore } from "@/stores/archive";
import { useInboxStore } from "@/stores/inbox";
import { useToastStore } from "@/stores/toast";

interface NextRow {
  readonly key: PullRequestKey;
  readonly ask: string | null;
}

function pageRowElements(): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>("[data-row-key]")).filter(
    (element) =>
      element.closest(".detail") === null &&
      element.closest("[data-pane-scroll]") === null,
  );
}

function nextRowInList(key: PullRequestKey): NextRow | null {
  const rows = pageRowElements();
  const index = rows.findIndex((row) => row.dataset.rowKey === keyText(key));
  if (index < 0) return null;
  const next = rows[index + 1];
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

    const openKey = current.value?.key ?? null;
    const affectsOpen = openKey !== null && sameKey(openKey, key);
    const next = affectsOpen ? nextRowInList(key) : null;

    const ok = takeOut
      ? await archive.takeOut([key])
      : await inbox.archive([key]);
    if (!ok) return false;

    if (
      affectsOpen &&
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
