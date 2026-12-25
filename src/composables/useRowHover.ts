import { nextTick, readonly, ref, type Ref } from "vue";

export interface RowHover {
  readonly hovered: Readonly<Ref<boolean>>;
  readonly onMouseenter: (event: MouseEvent) => Promise<void>;
  readonly onMouseleave: () => void;
}

/** Where the mouse was last seen. */
let lastPlace: { readonly x: number; readonly y: number } | null = null;
/** The row the mouse is on. */
let current: { readonly element: Node; readonly hovered: Ref<boolean> } | null = null;
let isWatching = false;

function rememberPlace(event: MouseEvent): void {
  lastPlace = { x: event.clientX, y: event.clientY };
}

function leaveRow(): void {
  if (current !== null) current.hovered.value = false;
  current = null;
}

function leaveRowUnlessInside(event: MouseEvent): void {
  if (event.target instanceof Node && !current?.element.contains(event.target)) leaveRow();
}

function watchMouse(): void {
  if (isWatching) return;
  isWatching = true;
  const options = { capture: true, passive: true };
  window.addEventListener("mousemove", rememberPlace, options);
  window.addEventListener("mouseover", leaveRowUnlessInside, options);
}

/** The browser reports the row before the move that led to it, so a mouse that moved isn't where it was. */
function hasMoved(event: MouseEvent): boolean {
  return lastPlace === null || lastPlace.x !== event.clientX || lastPlace.y !== event.clientY;
}

function repeatMove({ clientX, clientY }: MouseEvent): void {
  document
    .elementFromPoint(clientX, clientY)
    ?.dispatchEvent(
      new PointerEvent("pointermove", { bubbles: true, clientX, clientY, pointerType: "mouse" }),
    );
}

/**
 * For rows that put their tooltips in only while the mouse is on them, because a list has hundreds.
 * That replaces what's under the mouse, with two consequences:
 *
 * - A tooltip opens when the mouse moves on it, but the move that led to the row came before its
 *   tooltips. It's repeated for them. Otherwise, stopping right on an icon shows nothing. A list
 *   that scrolls under a mouse at rest stays quiet.
 * - WebKit doesn't always say that the mouse left a row whose parts were replaced. So a row also
 *   ends when the mouse is over anything else.
 */
export function useRowHover(): RowHover {
  watchMouse();
  const hovered = ref(false);

  async function onMouseenter(event: MouseEvent): Promise<void> {
    const moved = hasMoved(event);
    rememberPlace(event);
    if (current?.hovered !== hovered && event.currentTarget instanceof Node) {
      leaveRow();
      current = { element: event.currentTarget, hovered };
      hovered.value = true;
    }
    if (!moved) return;
    await nextTick();
    repeatMove(event);
  }

  function onMouseleave(): void {
    if (current?.hovered === hovered) leaveRow();
  }

  return { hovered: readonly(hovered), onMouseenter, onMouseleave };
}
