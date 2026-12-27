import { nextTick, onScopeDispose, shallowRef, watch, type Ref } from "vue";
import { useRafFn } from "@vueuse/core";

import { prefersReducedMotion } from "@/lib/motion";
import {
  limitOffset,
  placeAt,
  roomFor,
  scrollSpeed,
  type RowBox,
} from "@/lib/reorder";

export interface ReorderOptions {
  /** The element whose children are the rows, in their order. */
  readonly list: Readonly<Ref<HTMLElement | null>>;
  /** Puts the row at `from` at `to`, at once. Called when it's let go in another place. */
  readonly move: (from: number, to: number) => void;
}

export interface RowAttrs {
  readonly class: string[];
  readonly style: { readonly transform: string } | undefined;
  readonly onPointerdown: (event: PointerEvent) => void;
}

interface DragState {
  readonly pointerId: number;
  readonly startY: number;
  readonly y: number;
  readonly list: HTMLElement;
  readonly from: number;
  readonly rows: readonly RowBox[];
  readonly scroller: HTMLElement | null;
  readonly startScrollTop: number;
  readonly held: boolean;
  readonly offset: number;
  readonly to: number;
}

const DRAG_DISTANCE = 4;
const GLIDE_MS = 150;
const LONGEST_FRAME_MS = 50;
const GRIP_SELECTOR = "[data-grip]";
const CONTROL_SELECTOR = "button, a, input, select";

function measureRows(list: HTMLElement): RowBox[] {
  return Array.from(list.children, (child) => {
    const row = child as HTMLElement;
    return { top: row.offsetTop, height: row.offsetHeight };
  });
}

function findScroller(list: HTMLElement): HTMLElement | null {
  let element = list.parentElement;
  while (element !== null) {
    const style = getComputedStyle(element);
    const scrolls = style.overflowY === "auto" || style.overflowY === "scroll";
    if (scrolls && element.scrollHeight > element.clientHeight) return element;
    element = element.parentElement;
  }
  return null;
}

/** A mouse can start anywhere on the row. A finger or a pen would scroll the page there. */
function canStartFrom(event: PointerEvent): boolean {
  const target = event.target;
  if (!(target instanceof Element)) return false;
  const handle = target.closest(GRIP_SELECTOR);
  if (event.pointerType !== "mouse") return handle !== null;
  const control = target.closest(CONTROL_SELECTOR);
  return control === null || control === handle;
}

/**
 * WebKit would select the texts that the pointer passes outside the list, and scroll
 * to them. A press on the handle can't do that, and has to give the handle the focus.
 */
function preventSelection(event: MouseEvent): void {
  const target = event.target;
  if (!(target instanceof Element) || target.closest(GRIP_SELECTOR) !== null) return;
  event.preventDefault();
  // A press on any other text takes the focus away, and its ring.
  if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
}

/** Scrolls while the pointer is near an edge, but no further than the list goes. */
function scrollAlong({ scroller, list, y }: DragState, milliseconds: number): void {
  if (scroller === null) return;
  const box = scroller.getBoundingClientRect();
  const rows = list.getBoundingClientRect();
  const speed = scrollSpeed(y, box.top, box.bottom);
  const beyond = speed > 0 ? rows.bottom - box.bottom : box.top - rows.top;
  if (speed === 0 || beyond <= 0) return;
  const way = (Math.abs(speed) * Math.min(LONGEST_FRAME_MS, milliseconds)) / 1000;
  scroller.scrollTop += Math.sign(speed) * Math.min(way, beyond);
}

/**
 * Dragging the rows of a list into another order. With pointer events, because on
 * Windows Tauri takes the events of HTML drag and drop, for files that are dropped
 * on the window.
 */
export function useReorder(options: ReorderOptions): {
  /** What each row needs, for `v-bind`: classes, `style` and `onPointerdown`. */
  rowAttrs(index: number): RowAttrs;
  /**
   * Runs `change` and lets every row glide from where it was to where it is then.
   * The row that was at `above` passes over the others.
   */
  glide(change: () => void, above?: number): Promise<void>;
} {
  const drag = shallowRef<DragState | null>(null);
  let controller: AbortController | null = null;

  /** Puts the held row under a pointer at `y`. */
  function follow(state: DragState, y: number): void {
    const scrolled = (state.scroller?.scrollTop ?? 0) - state.startScrollTop;
    const offset = limitOffset(state.rows, state.from, y - state.startY + scrolled);
    if (state.held && y === state.y && offset === state.offset) return;
    const to = placeAt(state.rows, state.from, offset);
    drag.value = { ...state, y, held: true, offset, to };
  }

  // The page also scrolls with the wheel, so the row follows in every frame.
  const { resume, pause } = useRafFn(
    ({ delta }) => {
      const current = drag.value;
      if (current === null) return;
      scrollAlong(current, delta);
      follow(current, current.y);
    },
    { immediate: false },
  );

  function finish(): void {
    controller?.abort();
    controller = null;
    pause();
    drag.value = null;
    document.documentElement.classList.remove("is-grabbing");
  }

  function cancel(state: DragState): void {
    void glide(finish, state.from);
  }

  function onKeyDown(event: KeyboardEvent): void {
    const current = drag.value;
    if (current === null || !current.held) return;
    // An arrow key would move a section under the held row, and letting go would
    // then move the wrong one.
    event.preventDefault();
    event.stopImmediatePropagation();
    if (event.key === "Escape") cancel(current);
  }

  function onPointerMove(event: PointerEvent): void {
    const current = drag.value;
    if (current === null || event.pointerId !== current.pointerId) return;
    // The button was let go somewhere else, and nobody said so.
    if (event.pointerType === "mouse" && event.buttons === 0) {
      cancel(current);
      return;
    }
    if (!current.held) {
      if (Math.abs(event.clientY - current.startY) < DRAG_DISTANCE) return;
      document.documentElement.classList.add("is-grabbing");
      if (current.scroller !== null) resume();
    }
    follow(current, event.clientY);
  }

  function onPointerUp(event: PointerEvent): void {
    const current = drag.value;
    if (current === null || event.pointerId !== current.pointerId) return;
    const { from, to } = current;
    void glide(() => {
      finish();
      if (to !== from) options.move(from, to);
    }, from);
  }

  function onPointerCancel(event: PointerEvent): void {
    const current = drag.value;
    if (current !== null && event.pointerId === current.pointerId) cancel(current);
  }

  function begin(index: number, event: PointerEvent): void {
    if (drag.value !== null) return;
    if (event.button !== 0 || !event.isPrimary || event.ctrlKey) return;
    const list = options.list.value;
    if (list === null || !canStartFrom(event)) return;
    const scroller = findScroller(list);
    drag.value = {
      pointerId: event.pointerId,
      startY: event.clientY,
      y: event.clientY,
      list,
      from: index,
      rows: measureRows(list),
      scroller,
      startScrollTop: scroller?.scrollTop ?? 0,
      held: false,
      offset: 0,
      to: index,
    };
    controller = new AbortController();
    const listening = { capture: true, signal: controller.signal };
    window.addEventListener("mousedown", preventSelection, listening);
    window.addEventListener("pointermove", onPointerMove, listening);
    window.addEventListener("pointerup", onPointerUp, listening);
    window.addEventListener("pointercancel", onPointerCancel, listening);
    window.addEventListener("keydown", onKeyDown, listening);
  }

  async function glide(change: () => void, above?: number): Promise<void> {
    const rows = prefersReducedMotion() ? [] : Array.from(options.list.value?.children ?? []);
    const before = rows.map((row) => ({ row, top: row.getBoundingClientRect().top }));
    change();
    await nextTick();
    for (const [index, { row, top }] of before.entries()) {
      const way = top - row.getBoundingClientRect().top;
      if (Math.abs(way) < 1) continue;
      const lift = index === above ? { zIndex: 1 } : {};
      // A glide may still be running, from the arrow key before. "add" keeps it
      // going under this one, so the row starts where it is on the screen.
      row.animate(
        [
          { transform: `translateY(${way}px)`, ...lift },
          { transform: "none", ...lift },
        ],
        { duration: GLIDE_MS, easing: "ease-out", composite: "add" },
      );
    }
  }

  function rowAttrs(index: number): RowAttrs {
    const current = drag.value;
    const onPointerdown = (event: PointerEvent): void => begin(index, event);
    if (current === null || !current.held) {
      return { class: ["sortable__row"], style: undefined, onPointerdown };
    }
    if (index === current.from) {
      return {
        class: ["sortable__row", "sortable__row--held"],
        style: { transform: `translateY(${current.offset}px)` },
        onPointerdown,
      };
    }
    const offset = roomFor(current.rows, current.from, current.to, index);
    return {
      class: ["sortable__row", "sortable__row--aside"],
      style: offset === 0 ? undefined : { transform: `translateY(${offset}px)` },
      onPointerdown,
    };
  }

  watch(options.list, (list) => {
    if (drag.value !== null && drag.value.list !== list) finish();
  });
  onScopeDispose(finish);

  return { rowAttrs, glide };
}
