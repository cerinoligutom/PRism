import { nextTick } from "vue";
import { useEventListener } from "@vueuse/core";
import { useRouter } from "vue-router";

import type { PullRequestKey, Row } from "@/api/types";
import { useOpenLink } from "@/composables/useOpenLink";
import {
  findRowElement,
  focusTitleByKey,
  useOpenPullRequest,
} from "@/composables/useOpenPullRequest";
import { useRowActions } from "@/composables/useRowActions";
import { isConversationKind } from "@/lib/asks";
import { keyFromText, sameKey } from "@/lib/keys";
import { parsePullRequestUrl, unravelUrl } from "@/lib/links";
import { focusPaneScroll, focusTitle, titleForRow } from "@/lib/rowElements";
import { useArchiveStore } from "@/stores/archive";
import { useInboxStore } from "@/stores/inbox";
import { useSyncStore } from "@/stores/sync";
import { useToastStore } from "@/stores/toast";

export interface KeyboardShortcutOptions {
  readonly openShortcuts: () => void;
}

interface RowInfo {
  readonly key: PullRequestKey;
  readonly url: string | null;
}

function isTypingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.isContentEditable) return true;
  const tag = target.tagName;
  return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";
}

function hasOpenDialog(): boolean {
  return document.querySelector('[role="dialog"]') !== null;
}

function titleElements(): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>("[data-row-title]")).filter(
    (element) => element.closest("[inert]") === null,
  );
}

function paneElement(): HTMLElement | null {
  return document.querySelector<HTMLElement>(".detail[data-row-key]");
}

function focusedRowElement(): HTMLElement | null {
  const active = document.activeElement;
  if (!(active instanceof HTMLElement)) return null;
  return active.closest<HTMLElement>("[data-row-key]");
}

function isFocusInPane(): boolean {
  const active = document.activeElement;
  return active instanceof HTMLElement && active.closest(".detail") !== null;
}

function keyForElement(element: HTMLElement | null): PullRequestKey | null {
  if (element === null) return null;
  const text = element.dataset.rowKey ?? "";
  return keyFromText(text);
}

function infoFromElement(element: HTMLElement): RowInfo | null {
  const key = keyForElement(element);
  if (key === null) return null;
  const url = element.dataset.rowUrl ?? "";
  return { key, url: url.length > 0 ? url : null };
}

function askForElement(element: HTMLElement | null): string | null {
  if (element === null) return null;
  const ask = element.dataset.rowAsk ?? "";
  return ask.length > 0 ? ask : null;
}

/** The ask that has the focus: a line of Activity, or a card of the opened pull request. */
function focusedAsk(): string | null {
  const active = document.activeElement;
  const card = active instanceof HTMLElement ? active.closest<HTMLElement>("[data-ask-key]") : null;
  return card?.dataset.askKey ?? askForElement(focusedRowElement());
}

function conversationKeys(row: Row): readonly string[] {
  return row.asks.filter((ask) => isConversationKind(ask.kind)).map((ask) => ask.key);
}

function searchInput(): HTMLInputElement | null {
  return document.querySelector<HTMLInputElement>("[data-search-input]");
}

function isPlatformChord(event: KeyboardEvent): boolean {
  return (event.metaKey && !event.ctrlKey) || (event.ctrlKey && !event.metaKey);
}

export function useKeyboardShortcuts(options: KeyboardShortcutOptions): void {
  const inbox = useInboxStore();
  const archive = useArchiveStore();
  const sync = useSyncStore();
  const toast = useToastStore();
  const actions = useRowActions();
  const { openLink } = useOpenLink();
  const router = useRouter();
  const { current, open, close, closeAndRestoreFocus } = useOpenPullRequest();

  async function focusSearch(): Promise<boolean> {
    const input = searchInput();
    if (input === null) return false;
    input.focus();
    if (document.activeElement === input) {
      input.select();
      return true;
    }
    if (current.value === null) return false;
    await close();
    await nextTick();
    const revealed = searchInput();
    if (revealed === null) return false;
    revealed.focus();
    revealed.select();
    return document.activeElement === revealed;
  }

  function paneKey(): PullRequestKey | null {
    return current.value?.key ?? null;
  }

  function currentRow(): RowInfo | null {
    const focused = focusedRowElement();
    if (focused !== null) {
      const info = infoFromElement(focused);
      if (info !== null) return info;
    }
    const key = paneKey();
    if (key === null) return null;
    const row = findRowElement(key, current.value?.ask ?? null) ?? paneElement();
    return row === null ? null : infoFromElement(row);
  }

  function currentPageRow(): HTMLElement | null {
    const focused = focusedRowElement();
    if (focused !== null && focused.closest(".detail") === null) {
      const key = keyForElement(focused);
      if (key === null) return null;
      return findRowElement(key, askForElement(focused)) ?? focused;
    }
    const key = paneKey();
    if (key === null) return null;
    return findRowElement(key, current.value?.ask ?? null);
  }

  function openGroupFromCurrentRow(target: "github" | "unravel"): boolean {
    const row = currentPageRow();
    const group = row?.closest<HTMLElement>("[data-row-group]") ?? null;
    const button = group?.querySelector<HTMLElement>(
      `[data-open-all="${target}"]`,
    );
    if (button === null || button === undefined) return false;
    button.click();
    return true;
  }

  function currentIndexIn(titles: readonly HTMLElement[]): number {
    const active = document.activeElement;
    if (active instanceof HTMLElement) {
      const row = active.closest<HTMLElement>("[data-row-key]");
      if (row !== null && row.closest(".detail") === null) {
        const title = titleForRow(row);
        if (title !== null) {
          const index = titles.indexOf(title);
          if (index >= 0) return index;
        }
      }
    }
    const key = paneKey();
    if (key === null) return -1;
    const row = findRowElement(key, current.value?.ask ?? null);
    const title = row === null ? null : titleForRow(row);
    return title === null ? -1 : titles.indexOf(title);
  }

  function showInPane(key: PullRequestKey, ask: string | null): void {
    void open(key, ask, { replace: true });
  }

  function moveRow(direction: 1 | -1): boolean {
    const titles = titleElements();
    if (titles.length === 0) return false;
    const currentIndex = currentIndexIn(titles);
    const nextIndex =
      currentIndex < 0
        ? direction > 0
          ? 0
          : titles.length - 1
        : Math.min(titles.length - 1, Math.max(0, currentIndex + direction));
    const target = titles[nextIndex];
    if (target === undefined) return false;
    const row = target.closest<HTMLElement>("[data-row-key]");
    const key = keyForElement(row);
    if (key === null) return false;
    focusTitle(target);
    if (paneKey() !== null) showInPane(key, askForElement(row));
    return true;
  }

  /**
   * The conversation to mark as done: the one with the focus, the one the pull
   * request was opened at, or the first. Null when what has the focus isn't one.
   */
  function conversationToFinish(row: Row): string | null {
    const conversations = conversationKeys(row);
    const focused = focusedAsk();
    if (focused !== null) return conversations.find((key) => key === focused) ?? null;
    const openedAt = current.value?.ask ?? null;
    return conversations.find((key) => key === openedAt) ?? conversations[0] ?? null;
  }

  /** Whether the row goes to another section of the inbox once its conversation is done. */
  function leavesWithConversation(row: Row): boolean {
    return (
      router.currentRoute.value.path === "/" &&
      row.section === "needs_reply" &&
      conversationKeys(row).length === 1
    );
  }

  async function markConversationDone(row: Row, ask: string): Promise<void> {
    const goesOn = current.value === null && leavesWithConversation(row);
    // Before the row moves, or the focus follows it and the list jumps.
    if (goesOn) moveRow(1);
    const ok = await inbox.markDone(row.key, [ask]);
    if (!ok && goesOn) focusTitleByKey(row.key);
    if (ok && current.value !== null) await focusPaneScroll();
  }

  async function openFromFocusedRow(): Promise<void> {
    const active = document.activeElement;
    if (!(active instanceof HTMLElement) || !active.matches("[data-row-title]")) return;
    const row = active.closest<HTMLElement>("[data-row-key]");
    const key = keyForElement(row);
    if (key === null) return;
    const ask = askForElement(row);
    const openState = current.value;
    const sameRow =
      openState !== null &&
      sameKey(openState.key, key) &&
      (ask === null || openState.ask === ask);
    if (!sameRow) await open(key, ask);
    await focusPaneScroll();
  }

  function handleSyncKey(event: KeyboardEvent): boolean {
    const isChord =
      isPlatformChord(event) &&
      !event.altKey &&
      !event.shiftKey &&
      (event.key === "r" || event.key === "R");
    if (event.key !== "F5" && !isChord) return false;
    event.preventDefault();
    if (!event.repeat) void sync.syncNow();
    return true;
  }

  function handleSettingsKey(event: KeyboardEvent): boolean {
    if (
      isPlatformChord(event) &&
      !event.altKey &&
      !event.shiftKey &&
      event.key === ","
    ) {
      event.preventDefault();
      void router.push("/settings");
      return true;
    }
    return false;
  }

  function handleSearchKey(event: KeyboardEvent): boolean {
    if (event.key === "/") {
      if (searchInput() !== null) {
        event.preventDefault();
        void focusSearch();
      }
      return true;
    }
    if (event.key === "?") {
      event.preventDefault();
      options.openShortcuts();
      return true;
    }
    if (
      isPlatformChord(event) &&
      !event.altKey &&
      !event.shiftKey &&
      (event.key === "k" || event.key === "K")
    ) {
      if (searchInput() !== null) {
        event.preventDefault();
        void focusSearch();
      }
      return true;
    }
    return false;
  }

  function handleEscapeKey(event: KeyboardEvent): boolean {
    if (event.key !== "Escape" || current.value === null) return false;
    event.preventDefault();
    void closeAndRestoreFocus();
    return true;
  }

  function handleMoveKey(event: KeyboardEvent): boolean {
    if (event.key === "j") {
      if (moveRow(1)) event.preventDefault();
      return true;
    }
    if (event.key === "k") {
      if (moveRow(-1)) event.preventDefault();
      return true;
    }
    if (event.key === "ArrowDown") {
      if (titleElements().length === 0 || isFocusInPane()) return false;
      if (moveRow(1)) event.preventDefault();
      return true;
    }
    if (event.key === "ArrowUp") {
      if (titleElements().length === 0 || isFocusInPane()) return false;
      if (moveRow(-1)) event.preventDefault();
      return true;
    }
    return false;
  }

  function handleUndoKey(event: KeyboardEvent): boolean {
    if (!isPlatformChord(event) || event.altKey || event.shiftKey) return false;
    if (event.key !== "z" && event.key !== "Z") return false;
    if (!toast.runLatestAction()) return false;
    event.preventDefault();
    return true;
  }

  function handleEnterKey(event: KeyboardEvent): boolean {
    if (event.key !== "Enter") return false;
    const active = document.activeElement;
    if (!(active instanceof HTMLElement) || !active.matches("[data-row-title]")) {
      return false;
    }
    event.preventDefault();
    void openFromFocusedRow();
    return true;
  }

  function handleRowKey(event: KeyboardEvent): boolean {
    const key = event.key.toLowerCase();
    if (key === "o" || key === "u") {
      if (event.shiftKey) {
        if (!openGroupFromCurrentRow(key === "o" ? "github" : "unravel")) return false;
        event.preventDefault();
        return true;
      }
      const info = currentRow();
      if (key === "o") {
        if (info?.url == null) return false;
        event.preventDefault();
        void openLink(info.url);
        return true;
      }
      const link = info?.url == null ? null : parsePullRequestUrl(info.url);
      if (link === null) return false;
      event.preventDefault();
      void openLink(unravelUrl(link));
      return true;
    }
    if (key === "d") {
      const info = currentRow();
      if (info === null) return false;
      const row = inbox.rows.find((item) => sameKey(item.key, info.key));
      const ask = row === undefined ? null : conversationToFinish(row);
      if (row === undefined || ask === null) return false;
      event.preventDefault();
      void markConversationDone(row, ask);
      return true;
    }
    if (key === "e") {
      const info = currentRow();
      if (info === null) return false;
      const known =
        inbox.rows.some((row) => sameKey(row.key, info.key)) ||
        archive.rows.some((row) => sameKey(row.key, info.key));
      if (!known) return false;
      event.preventDefault();
      void actions.archiveRow(info.key);
      return true;
    }
    return false;
  }

  useEventListener(window, "keydown", (event: KeyboardEvent) => {
    if (handleSyncKey(event)) return;
    if (event.defaultPrevented) return;
    if (hasOpenDialog()) return;
    if (handleSettingsKey(event)) return;
    if (isTypingTarget(event.target)) return;
    if (handleSearchKey(event)) return;
    if (handleUndoKey(event)) return;
    if (event.metaKey || event.ctrlKey || event.altKey) return;
    if (handleEscapeKey(event)) return;
    if (handleMoveKey(event)) return;
    if (handleEnterKey(event)) return;
    // One press acts on one pull request, however long the key is held.
    if (!event.repeat) handleRowKey(event);
  });
}
