import { useEventListener } from "@vueuse/core";

import { backend } from "@/api";
import type { PullRequestKey } from "@/api/types";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { isConversationKind } from "@/lib/asks";
import { keyFromText, sameKey } from "@/lib/keys";
import { useInboxStore } from "@/stores/inbox";
import { useSyncStore } from "@/stores/sync";
import { useToastStore } from "@/stores/toast";

export interface KeyboardShortcutOptions {
  readonly openShortcuts: () => void;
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

function focusTitle(element: HTMLElement): void {
  element.focus({ preventScroll: true });
  if (typeof element.scrollIntoView === "function") {
    element.scrollIntoView({ block: "nearest" });
  }
}

function focusedRowKey(): string | null {
  const active = document.activeElement;
  if (!(active instanceof HTMLElement)) return null;
  return active.closest<HTMLElement>("[data-row-key]")?.dataset.rowKey ?? null;
}

function focusedRowUrl(): string | null {
  const active = document.activeElement;
  if (!(active instanceof HTMLElement)) return null;
  const row = active.closest<HTMLElement>("[data-row-key]");
  return row?.dataset.rowUrl ?? null;
}

function focusSearch(): void {
  const input = document.querySelector<HTMLInputElement>("[data-search-input]");
  if (input === null) return;
  input.focus();
  input.select();
}

function isPlatformChord(event: KeyboardEvent): boolean {
  return (event.metaKey && !event.ctrlKey) || (event.ctrlKey && !event.metaKey);
}

export function useKeyboardShortcuts(options: KeyboardShortcutOptions): void {
  const inbox = useInboxStore();
  const sync = useSyncStore();
  const toast = useToastStore();
  const { current, close } = useOpenPullRequest();

  function moveRow(direction: 1 | -1): void {
    const titles = titleElements();
    if (titles.length === 0) return;
    const active = document.activeElement;
    let currentIndex = -1;
    if (active instanceof HTMLElement) {
      const row = active.closest<HTMLElement>("[data-row-key]");
      const title = row?.querySelector<HTMLElement>("[data-row-title]") ?? null;
      if (title !== null) currentIndex = titles.indexOf(title);
    }
    let nextIndex: number;
    if (currentIndex < 0) nextIndex = direction > 0 ? 0 : titles.length - 1;
    else nextIndex = Math.min(titles.length - 1, Math.max(0, currentIndex + direction));
    const target = titles[nextIndex];
    if (target !== undefined) focusTitle(target);
  }

  function findFocusedRow(): PullRequestKey | null {
    const text = focusedRowKey();
    if (text === null) return null;
    const key = keyFromText(text);
    if (key === null) return null;
    const row = inbox.rows.find((item) => sameKey(item.key, key));
    return row?.key ?? key;
  }

  async function openUrlSafe(url: string): Promise<void> {
    try {
      await backend.openUrl(url);
    } catch {
      toast.show("Couldn't open GitHub.", { variant: "danger" });
    }
  }

  async function markFirstConversationDone(): Promise<void> {
    const key = findFocusedRow();
    if (key === null) return;
    const row = inbox.rows.find((item) => sameKey(item.key, key));
    if (row === undefined) return;
    const ask = row.asks.find((item) => isConversationKind(item.kind));
    if (ask === undefined) return;
    await inbox.markDone(row.key, [ask.key]);
  }

  async function archiveFocused(): Promise<void> {
    const key = findFocusedRow();
    if (key === null) return;
    const openKey = current.value?.key ?? null;
    const ok = await inbox.archive([key]);
    if (ok && openKey !== null && sameKey(openKey, key)) await close();
  }

  useEventListener(window, "keydown", (event: KeyboardEvent) => {
    if (event.defaultPrevented) return;
    if (hasOpenDialog()) return;
    if (isTypingTarget(event.target)) return;

    const chord = isPlatformChord(event);
    if (chord && !event.altKey && !event.shiftKey) {
      if (event.key === "r" || event.key === "R") {
        event.preventDefault();
        void sync.syncNow();
        return;
      }
      if (event.key === "k" || event.key === "K") {
        event.preventDefault();
        focusSearch();
        return;
      }
    }

    if (event.metaKey || event.ctrlKey || event.altKey) return;

    if (event.key === "/") {
      event.preventDefault();
      focusSearch();
      return;
    }
    if (event.key === "?") {
      event.preventDefault();
      options.openShortcuts();
      return;
    }
    if (event.key === "Escape") {
      if (current.value !== null) {
        event.preventDefault();
        void close();
      }
      return;
    }
    if (event.key === "j" || event.key === "ArrowDown") {
      event.preventDefault();
      moveRow(1);
      return;
    }
    if (event.key === "k" || event.key === "ArrowUp") {
      event.preventDefault();
      moveRow(-1);
      return;
    }
    if (event.key === "Enter") {
      const active = document.activeElement;
      if (active instanceof HTMLElement && active.matches("[data-row-title]")) {
        event.preventDefault();
        active.click();
      }
      return;
    }
    if (event.key === "o" || event.key === "O") {
      const url = focusedRowUrl();
      if (url !== null) {
        event.preventDefault();
        void openUrlSafe(url);
      }
      return;
    }
    if (event.key === "d" || event.key === "D") {
      if (focusedRowKey() !== null) {
        event.preventDefault();
        void markFirstConversationDone();
      }
      return;
    }
    if (event.key === "e" || event.key === "E") {
      if (focusedRowKey() !== null) {
        event.preventDefault();
        void archiveFocused();
      }
    }
  });
}
