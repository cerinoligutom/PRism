import { nextTick } from "vue";

import { moveFocus } from "@/lib/focus";

/** The focusable title element inside a row, or the row itself when it is the title. */
export function titleForRow(row: HTMLElement): HTMLElement | null {
  if (row.matches("[data-row-title]")) return row;
  return row.querySelector<HTMLElement>("[data-row-title]");
}

/** Focus a row title without scrolling the page, then bring its whole row into view. */
export function focusTitle(element: HTMLElement): void {
  moveFocus(element, { preventScroll: true });
  const row = element.closest<HTMLElement>("[data-row-key]") ?? element;
  if (typeof row.scrollIntoView === "function") {
    row.scrollIntoView({ block: "nearest" });
  }
}

/** Puts the focus on the part of the opened pull request that scrolls. */
export async function focusPaneScroll(): Promise<void> {
  await nextTick();
  moveFocus(document.querySelector<HTMLElement>("[data-pane-scroll]"), { preventScroll: true });
}

/** Puts the focus on the last row of the page, if there is one. */
export async function focusLastRow(): Promise<void> {
  await nextTick();
  const row = pageRowElements().at(-1);
  const title = row === undefined ? null : titleForRow(row);
  if (title !== null) focusTitle(title);
}

/** Rows on the current page, never the copy of the open row on the pane root or an inert sample. */
export function pageRowElements(root: ParentNode = document): HTMLElement[] {
  return Array.from(root.querySelectorAll<HTMLElement>("[data-row-key]")).filter(
    (element) => element.closest(".detail") === null && element.closest("[inert]") === null,
  );
}
