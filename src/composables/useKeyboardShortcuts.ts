import { nextTick, onScopeDispose, watch } from "vue";
import { useEventListener } from "@vueuse/core";
import { useRoute } from "vue-router";

import { backend } from "@/api";
import type { PullRequestKey } from "@/api/types";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { isConversationKind } from "@/lib/asks";
import { keyFromText, keyText, sameKey } from "@/lib/keys";
import { unravelUrl } from "@/lib/links";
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
  readonly unravel: string | null;
  readonly doneAsk: string | null;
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
  return Array.from(document.querySelectorAll<HTMLElement>("[data-row-title]"));
}

function rowElements(): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>("[data-row-key]"));
}

function findRowElement(key: PullRequestKey): HTMLElement | null {
  const wanted = keyText(key);
  return rowElements().find((element) => element.dataset.rowKey === wanted) ?? null;
}

function focusedRowElement(): HTMLElement | null {
  const active = document.activeElement;
  if (!(active instanceof HTMLElement)) return null;
  return active.closest<HTMLElement>("[data-row-key]");
}

function isFocusInPane(): boolean {
  const active = document.activeElement;
  return (
    active instanceof HTMLElement &&
    active.closest(".detail, [data-pane-scroll], [data-pane]") !== null
  );
}

function focusTitle(element: HTMLElement): void {
  element.focus({ preventScroll: true });
  if (typeof element.scrollIntoView === "function") {
    element.scrollIntoView({ block: "nearest" });
  }
}

function focusTitleByKey(key: PullRequestKey): boolean {
  const row = findRowElement(key);
  const title = row?.querySelector<HTMLElement>("[data-row-title]") ?? null;
  if (title === null) return false;
  focusTitle(title);
  return true;
}

function keyForElement(element: HTMLElement | null): PullRequestKey | null {
  if (element === null) return null;
  const text = element.dataset.rowKey ?? "";
  return keyFromText(text);
}

function infoFromElement(element: HTMLElement): RowInfo | null {
  const key = keyForElement(element);
  if (key === null) return null;
  const doneAsk = element.dataset.rowDoneAsk ?? "";
  return {
    key,
    url: element.dataset.rowUrl ?? null,
    unravel: element.dataset.rowUnravel ?? null,
    doneAsk: doneAsk.length > 0 ? doneAsk : null,
  };
}

function focusSearch(): boolean {
  const input = document.querySelector<HTMLInputElement>("[data-search-input]");
  if (input === null) return false;
  input.focus();
  input.select();
  return true;
}

function isPlatformChord(event: KeyboardEvent): boolean {
  return (event.metaKey && !event.ctrlKey) || (event.ctrlKey && !event.metaKey);
}

function replacementAfter(
  order: readonly PullRequestKey[],
  index: number,
): PullRequestKey | null {
  if (index < 0) return null;
  return order[index + 1] ?? order[index - 1] ?? null;
}

export function useKeyboardShortcuts(options: KeyboardShortcutOptions): void {
  const inbox = useInboxStore();
  const archive = useArchiveStore();
  const sync = useSyncStore();
  const toast = useToastStore();
  const route = useRoute();
  const { current, open, close } = useOpenPullRequest();

  let pendingPaneKey: PullRequestKey | null = null;
  const timers = new Set<number>();

  onScopeDispose(() => {
    for (const timer of timers) window.clearTimeout(timer);
    timers.clear();
  });

  function later(callback: () => void, ms: number): void {
    const timer = window.setTimeout(() => {
      timers.delete(timer);
      callback();
    }, ms);
    timers.add(timer);
  }

  function waitForDetach(element: HTMLElement, callback: () => void): void {
    let attempts = 0;
    const detached = (): boolean => {
      if (element.isConnected) return false;
      callback();
      return true;
    };
    if (detached()) return;
    const poll = (): void => {
      if (detached()) return;
      attempts += 1;
      if (attempts >= 80) return;
      later(poll, 16);
    };
    later(poll, 0);
  }

  watch(current, (next) => {
    if (pendingPaneKey === null) return;
    if (next === null || sameKey(next.key, pendingPaneKey)) pendingPaneKey = null;
  });

  function paneKey(): PullRequestKey | null {
    if (pendingPaneKey !== null) return pendingPaneKey;
    return current.value?.key ?? null;
  }

  function infoFromStores(key: PullRequestKey): RowInfo | null {
    const row =
      inbox.rows.find((item) => sameKey(item.key, key)) ??
      archive.rows.find((item) => sameKey(item.key, key));
    if (row === undefined) return null;
    return {
      key: row.key,
      url: row.url,
      unravel: unravelUrl(row),
      doneAsk: row.asks.find((ask) => isConversationKind(ask.kind))?.key ?? null,
    };
  }

  function currentRow(): RowInfo | null {
    const focused = focusedRowElement();
    if (focused !== null) {
      const info = infoFromElement(focused);
      if (info !== null) return info;
    }
    const key = paneKey();
    if (key === null) return null;
    const inDom = findRowElement(key);
    if (inDom !== null) {
      const info = infoFromElement(inDom);
      if (info !== null) return info;
    }
    return infoFromStores(key);
  }

  function currentIndexIn(titles: readonly HTMLElement[]): number {
    const active = document.activeElement;
    if (active instanceof HTMLElement) {
      const row = active.closest<HTMLElement>("[data-row-key]");
      const title = row?.querySelector<HTMLElement>("[data-row-title]") ?? null;
      if (title !== null) return titles.indexOf(title);
    }
    const key = paneKey();
    if (key === null) return -1;
    const row = findRowElement(key);
    const title = row?.querySelector<HTMLElement>("[data-row-title]") ?? null;
    return title === null ? -1 : titles.indexOf(title);
  }

  function showInPane(key: PullRequestKey | null): void {
    if (key === null) {
      pendingPaneKey = null;
      void close();
      return;
    }
    pendingPaneKey = key;
    void open(key, null, { replace: true });
  }

  function selectTitle(key: PullRequestKey): void {
    focusTitleByKey(key);
    if (paneKey() !== null) showInPane(key);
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
    const key = keyForElement(target.closest<HTMLElement>("[data-row-key]"));
    if (key === null) return false;
    selectTitle(key);
    return true;
  }

  async function focusPaneScroll(): Promise<void> {
    await nextTick();
    const scroll =
      document.querySelector<HTMLElement>("[data-pane-scroll]") ??
      document.querySelector<HTMLElement>(".detail__scroll");
    scroll?.focus({ preventScroll: true });
  }

  async function openFromFocusedRow(): Promise<void> {
    const active = document.activeElement;
    if (!(active instanceof HTMLElement) || !active.matches("[data-row-title]")) return;
    const key = keyForElement(active.closest<HTMLElement>("[data-row-key]"));
    if (key === null) return;
    const openKey = current.value?.key ?? null;
    if (openKey === null || !sameKey(openKey, key)) await open(key);
    await focusPaneScroll();
  }

  async function closeAndRestoreFocus(): Promise<void> {
    const key = current.value?.key ?? null;
    await close();
    await nextTick();
    if (key !== null) focusTitleByKey(key);
  }

  async function openUrlSafe(url: string): Promise<void> {
    try {
      await backend.openUrl(url);
    } catch {
      toast.show("Couldn't open the link.", { variant: "danger" });
    }
  }

  function advanceRemovedRow(
    replacement: PullRequestKey | null,
    hadFocus: boolean,
    paneWasOpen: boolean,
  ): void {
    if (paneWasOpen) showInPane(replacement);
    if (hadFocus) {
      if (replacement !== null) focusTitleByKey(replacement);
      else if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
    }
  }

  async function archiveOrTakeOut(): Promise<void> {
    const info = currentRow();
    if (info === null) return;
    const titles = titleElements();
    const order: PullRequestKey[] = [];
    for (const title of titles) {
      const key = keyForElement(title.closest<HTMLElement>("[data-row-key]"));
      if (key !== null) order.push(key);
    }
    const currentIndex = order.findIndex((key) => sameKey(key, info.key));
    const replacement = replacementAfter(order, currentIndex);
    const hadFocus = focusedRowElement()?.dataset.rowKey === keyText(info.key);
    const openKey = paneKey();
    const paneWasOpen = openKey !== null && sameKey(openKey, info.key);

    if (paneWasOpen) showInPane(replacement);
    if (hadFocus) {
      if (replacement !== null) focusTitleByKey(replacement);
      else if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
    }

    const archiveRoute = route.name === "archive" || route.path === "/archive";
    const ok = archiveRoute
      ? await archive.takeOut([info.key])
      : await inbox.archive([info.key]);

    if (!ok) {
      if (paneWasOpen) showInPane(info.key);
      if (hadFocus) focusTitleByKey(info.key);
    }
  }

  async function markDoneCurrent(): Promise<void> {
    const info = currentRow();
    if (info === null || info.doneAsk === null) return;
    const titles = titleElements();
    const order: PullRequestKey[] = [];
    for (const title of titles) {
      const key = keyForElement(title.closest<HTMLElement>("[data-row-key]"));
      if (key !== null) order.push(key);
    }
    const index = order.findIndex((key) => sameKey(key, info.key));
    const replacement = replacementAfter(order, index);
    const hadFocus = focusedRowElement()?.dataset.rowKey === keyText(info.key);
    const openKey = paneKey();
    const paneWasOpen = openKey !== null && sameKey(openKey, info.key);
    const oldRow = focusedRowElement() ?? findRowElement(info.key);
    const oldTitle = oldRow?.querySelector<HTMLElement>("[data-row-title]") ?? null;

    const ok = await inbox.markDone(info.key, [info.doneAsk]);
    if (!ok || oldTitle === null) return;

    waitForDetach(oldTitle, () => {
      if (findRowElement(info.key) !== null) {
        if (hadFocus) focusTitleByKey(info.key);
        return;
      }
      advanceRemovedRow(replacement, hadFocus, paneWasOpen);
    });
  }

  function handleSyncKey(event: KeyboardEvent): boolean {
    if (event.key === "F5") {
      event.preventDefault();
      void sync.syncNow();
      return true;
    }
    if (
      isPlatformChord(event) &&
      !event.altKey &&
      !event.shiftKey &&
      (event.key === "r" || event.key === "R")
    ) {
      event.preventDefault();
      void sync.syncNow();
      return true;
    }
    return false;
  }

  function handleSearchKey(event: KeyboardEvent): boolean {
    if (event.key === "/") {
      if (focusSearch()) event.preventDefault();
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
      if (focusSearch()) event.preventDefault();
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
    const key = event.key;
    if (key === "o" || key === "O") {
      const info = currentRow();
      if (info?.url == null) return false;
      event.preventDefault();
      void openUrlSafe(info.url);
      return true;
    }
    if (key === "u" || key === "U") {
      const info = currentRow();
      if (info?.unravel == null) return false;
      event.preventDefault();
      void openUrlSafe(info.unravel);
      return true;
    }
    if (key === "d" || key === "D") {
      if (currentRow()?.doneAsk == null) return false;
      event.preventDefault();
      void markDoneCurrent();
      return true;
    }
    if (key === "e" || key === "E") {
      if (currentRow() === null) return false;
      event.preventDefault();
      void archiveOrTakeOut();
      return true;
    }
    return false;
  }

  useEventListener(window, "keydown", (event: KeyboardEvent) => {
    if (handleSyncKey(event)) return;
    if (event.defaultPrevented) return;
    if (hasOpenDialog()) return;
    if (isTypingTarget(event.target)) return;
    if (handleSearchKey(event)) return;
    if (event.metaKey || event.ctrlKey || event.altKey) return;
    if (handleEscapeKey(event)) return;
    if (handleMoveKey(event)) return;
    if (handleEnterKey(event)) return;
    handleRowKey(event);
  });
}
