/** The link the router marks as the current page, usually the active one in the sidebar. */
export function activePageLink(): HTMLElement | null {
  if (typeof document === "undefined") return null;
  return document.querySelector<HTMLElement>('[aria-current="page"]');
}
