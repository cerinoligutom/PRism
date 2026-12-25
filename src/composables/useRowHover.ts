import { nextTick, readonly, ref, type Ref } from "vue";

export interface RowHover {
  readonly hovered: Readonly<Ref<boolean>>;
  readonly onMouseenter: (event: MouseEvent) => Promise<void>;
  readonly onMouseleave: () => void;
}

/** Where the mouse was when it last moved. */
let lastMove: { readonly x: number; readonly y: number } | null = null;
let isWatching = false;

function watchMoves(): void {
  if (isWatching) return;
  isWatching = true;
  window.addEventListener(
    "mousemove",
    (event) => {
      lastMove = { x: event.clientX, y: event.clientY };
    },
    { capture: true, passive: true },
  );
}

/** The browser reports the row before the move that led to it, so a mouse that moved isn't where it was. */
function hasMoved(event: MouseEvent): boolean {
  return lastMove === null || lastMove.x !== event.clientX || lastMove.y !== event.clientY;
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
 *
 * A tooltip opens when the mouse moves on it. The move that led to the row came before its tooltips,
 * so it's repeated for them. Otherwise, stopping right on an icon shows nothing. A list that scrolls
 * under a mouse at rest stays quiet.
 */
export function useRowHover(): RowHover {
  watchMoves();
  const hovered = ref(false);

  async function onMouseenter(event: MouseEvent): Promise<void> {
    hovered.value = true;
    if (!hasMoved(event)) return;
    await nextTick();
    repeatMove(event);
  }

  function onMouseleave(): void {
    hovered.value = false;
  }

  return { hovered: readonly(hovered), onMouseenter, onMouseleave };
}
