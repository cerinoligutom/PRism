/** The focusable title element inside a row, or the row itself when it is the title. */
export function titleForRow(row: HTMLElement): HTMLElement | null {
  if (row.matches("[data-row-title]")) return row;
  return row.querySelector<HTMLElement>("[data-row-title]");
}

/** Focus a row title without scrolling the page, then bring its whole row into view. */
export function focusTitle(element: HTMLElement): void {
  element.focus({ preventScroll: true });
  const row = element.closest<HTMLElement>("[data-row-key]") ?? element;
  if (typeof row.scrollIntoView === "function") {
    row.scrollIntoView({ block: "nearest" });
  }
}

/** Rows on the current page, never the copy of the open row on the pane root. */
export function pageRowElements(root: ParentNode = document): HTMLElement[] {
  return Array.from(root.querySelectorAll<HTMLElement>("[data-row-key]")).filter(
    (element) => element.closest(".detail") === null,
  );
}
