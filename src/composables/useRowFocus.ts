import { onBeforeUnmount, onMounted, type Ref } from "vue";
import { useEventListener } from "@vueuse/core";

interface FocusSnapshot {
  readonly key: string;
  readonly ask: string;
  readonly index: number;
}

function titleForRow(row: HTMLElement): HTMLElement | null {
  if (row.matches("[data-row-title]")) return row;
  return row.querySelector<HTMLElement>("[data-row-title]");
}

function focusTitle(element: HTMLElement): void {
  element.focus({ preventScroll: true });
  if (typeof element.scrollIntoView === "function") {
    element.scrollIntoView({ block: "nearest" });
  }
}

/**
 * Keeps a focused row current across data changes. It remembers the row and
 * its position before a change, then focuses the same pull request where it
 * is now, the row in the same position, or the last row.
 */
export function useRowFocus(container: Ref<HTMLElement | null>): void {
  let snapshot: FocusSnapshot | null = null;
  let observer: MutationObserver | null = null;

  function rows(): HTMLElement[] {
    const root = container.value;
    if (root === null) return [];
    return Array.from(root.querySelectorAll<HTMLElement>("[data-row-key]")).filter(
      (row) => row.closest(".detail") === null,
    );
  }

  function remember(row: HTMLElement, index: number): void {
    snapshot = {
      key: row.dataset.rowKey ?? "",
      ask: row.dataset.rowAsk ?? "",
      index,
    };
  }

  function rowForIdentity(list: readonly HTMLElement[], current: FocusSnapshot): HTMLElement | null {
    const sameKey = list.filter((row) => (row.dataset.rowKey ?? "") === current.key);
    if (sameKey.length === 0) return null;
    if (current.ask.length > 0) {
      const exact = sameKey.find((row) => (row.dataset.rowAsk ?? "") === current.ask);
      if (exact !== undefined) return exact;
    }
    return sameKey[0] ?? null;
  }

  function onFocusIn(event: FocusEvent): void {
    const target = event.target;
    const root = container.value;
    const row = target instanceof HTMLElement ? target.closest<HTMLElement>("[data-row-key]") : null;
    if (root === null || row === null || !root.contains(row) || row.closest(".detail") !== null) {
      snapshot = null;
      return;
    }
    remember(row, rows().indexOf(row));
  }

  function onFocusOut(event: FocusEvent): void {
    if (snapshot === null) return;
    const target = event.target;
    const row = target instanceof HTMLElement ? target.closest<HTMLElement>("[data-row-key]") : null;
    const related = event.relatedTarget;
    if (row !== null && related instanceof Node && row.contains(related)) return;
    if (related instanceof Node || row === null) {
      snapshot = null;
      return;
    }
    const captured = snapshot;
    queueMicrotask(() => {
      if (snapshot !== captured || !row.isConnected) return;
      const active = document.activeElement;
      if (!(active instanceof HTMLElement && row.contains(active))) snapshot = null;
    });
  }

  function onMutations(): void {
    if (snapshot === null) return;
    const root = container.value;
    if (root === null) return;
    const currentRows = rows();
    const active = document.activeElement;
    const activeRow =
      active instanceof HTMLElement ? active.closest<HTMLElement>("[data-row-key]") : null;
    if (
      activeRow !== null &&
      root.contains(activeRow) &&
      activeRow.closest(".detail") === null
    ) {
      const index = currentRows.indexOf(activeRow);
      if (index >= 0) remember(activeRow, index);
      else snapshot = null;
      return;
    }

    let target = rowForIdentity(currentRows, snapshot);
    if (target === null && currentRows.length > 0) {
      const index = Math.min(Math.max(snapshot.index, 0), currentRows.length - 1);
      target = currentRows[index] ?? null;
    }
    if (target === null) {
      snapshot = null;
      return;
    }
    const title = titleForRow(target);
    if (title === null) {
      snapshot = null;
      return;
    }
    remember(target, currentRows.indexOf(target));
    focusTitle(title);
  }

  useEventListener(document, "focusin", onFocusIn);
  useEventListener(document, "focusout", onFocusOut);

  onMounted(() => {
    const root = container.value;
    if (root === null || typeof MutationObserver === "undefined") return;
    observer = new MutationObserver(onMutations);
    observer.observe(root, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ["data-row-key", "data-row-ask"],
    });
  });

  onBeforeUnmount(() => {
    observer?.disconnect();
    observer = null;
    snapshot = null;
  });
}
