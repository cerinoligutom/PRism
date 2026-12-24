/** The link the router marks as the current page, usually the active one in the sidebar. */
export function activePageLink(): HTMLElement | null {
  if (typeof document === "undefined") return null;
  return document.querySelector<HTMLElement>('[aria-current="page"]');
}

let lastInputWasKey = false;

window.addEventListener(
  "keydown",
  (event) => {
    if (!event.ctrlKey && !event.metaKey && !event.altKey) lastInputWasKey = true;
  },
  { capture: true },
);
window.addEventListener(
  "pointerdown",
  () => {
    lastInputWasKey = false;
  },
  { capture: true },
);

/**
 * Puts the focus on an element, with its ring if a key led there. Chromium finds
 * that out itself. WebKit goes by how the element before got the focus, and on
 * Linux a click focuses links and buttons, so `j` and `k` would move a focus that
 * nobody sees.
 */
export function moveFocus(
  element: HTMLElement | null | undefined,
  options: FocusOptions = {},
): void {
  element?.focus(lastInputWasKey ? { ...options, focusVisible: true } : options);
}
