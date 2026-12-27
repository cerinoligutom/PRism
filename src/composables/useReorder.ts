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
const FRAME_MS = 50;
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

function rememberTops(list: HTMLElement | null): Map<Element, number> {
  const tops = new Map<Element, number>();
  if (list === null) return tops;
  for (const row of Array.from(list.children)) {
    tops.set(row, row.getBoundingClientRect().top);
  }
  return tops;
}

// Pointer events rather than HTML drag and drop: on Windows, Tauri takes
// dragstart for files dropped on the window, so it would never work there.
function canStartFrom(event: PointerEvent): boolean {
  const target = event.target;
  if (!(target instanceof Element)) return false;
  const handle = target.closest(GRIP_SELECTOR);
  if (event.pointerType !== "mouse") return handle !== null;
  const control = target.closest(CONTROL_SELECTOR);
  return control === null || control === handle;
}

/** Dragging the rows of a list into another order. */
export function useReorder(options: ReorderOptions): {
  /** What each row needs, for `v-bind`: classes, `style` and `onPointerdown`. */
  rowAttrs(index: number): RowAttrs;
  /**
   * Runs `change` and lets every row glide from where it was to where it is
   * then; `above` is the row to keep above the others, by its old index.
   */
  glide(change: () => void, above?: number): Promise<void>;
} {
  const drag = shallowRef<DragState | null>(null);
  let controller: AbortController | null = null;

  function scrollDelta(state: DragState): number {
    if (state.scroller === null) return 0;
    return state.scroller.scrollTop - state.startScrollTop;
  }

  function offsetFor(state: DragState, y: number): number {
    return limitOffset(state.rows, state.from, y - state.startY + scrollDelta(state));
  }

  function finish(): void {
    const current = drag.value;
    controller?.abort();
    controller = null;
    pause();
    drag.value = null;
    if (current !== null) document.documentElement.classList.remove("is-grabbing");
  }

  function scrollFor(state: DragState, delta: number): void {
    const scroller = state.scroller;
    if (scroller === null) return;
    const box = scroller.getBoundingClientRect();
    const listRect = state.list.getBoundingClientRect();
    const speed = scrollSpeed(state.y, box.top, box.bottom);
    const step = (speed * Math.min(FRAME_MS, delta)) / 1000;
    if (step === 0) return;
    const edge = step > 0 ? listRect.bottom - box.bottom : box.top - listRect.top;
    const distance = Math.min(Math.abs(step), Math.max(0, edge));
    if (distance > 0) scroller.scrollTop += step > 0 ? distance : -distance;
  }

  const { resume, pause } = useRafFn(
    ({ delta }) => {
      const current = drag.value;
      if (current === null || !current.held || current.scroller === null) return;
      scrollFor(current, delta);
      const offset = offsetFor(current, current.y);
      const to = placeAt(current.rows, current.from, offset);
      if (offset !== current.offset || to !== current.to) {
        drag.value = { ...current, offset, to };
      }
    },
    { immediate: false },
  );

  function cancel(): void {
    const current = drag.value;
    if (current === null) return;
    if (!current.held) {
      finish();
      return;
    }
    void glide(finish, current.from);
  }

  function onKeyDown(event: KeyboardEvent): void {
    const current = drag.value;
    if (current === null || !current.held) return;
    // The held row still has its old index in the order, so letting another key
    // move a section now would make letting go move the wrong one.
    event.preventDefault();
    event.stopImmediatePropagation();
    if (event.key === "Escape") cancel();
  }

  function onPointerMove(event: PointerEvent): void {
    const current = drag.value;
    if (current === null || event.pointerId !== current.pointerId) return;
    if (event.pointerType === "mouse" && event.buttons === 0) {
      cancel();
      return;
    }
    if (!current.held && Math.abs(event.clientY - current.startY) < DRAG_DISTANCE) return;
    const offset = offsetFor(current, event.clientY);
    const to = placeAt(current.rows, current.from, offset);
    const next = { ...current, y: event.clientY, held: true, offset, to };
    if (!current.held) {
      document.documentElement.classList.add("is-grabbing");
      drag.value = next;
      if (next.scroller !== null) resume();
      return;
    }
    drag.value = next;
  }

  function onPointerUp(event: PointerEvent): void {
    const current = drag.value;
    if (current === null || event.pointerId !== current.pointerId) return;
    if (!current.held) {
      finish();
      return;
    }
    const offset = offsetFor(current, current.y);
    const to = placeAt(current.rows, current.from, offset);
    const from = current.from;
    const move = options.move;
    void glide(() => {
      finish();
      if (to !== from) move(from, to);
    }, from);
  }

  function onPointerCancel(event: PointerEvent): void {
    const current = drag.value;
    if (current === null || event.pointerId !== current.pointerId) return;
    cancel();
  }

  function begin(index: number, event: PointerEvent): void {
    if (drag.value !== null) return;
    if (event.button !== 0 || !event.isPrimary || event.ctrlKey) return;
    const list = options.list.value;
    if (list === null || index < 0 || index >= list.children.length) return;
    if (!canStartFrom(event)) return;
    const rows = measureRows(list);
    if (rows[index] === undefined) return;
    const scroller = findScroller(list);
    controller = new AbortController();
    const signal = controller.signal;
    drag.value = {
      pointerId: event.pointerId,
      startY: event.clientY,
      y: event.clientY,
      list,
      from: index,
      rows,
      scroller,
      startScrollTop: scroller?.scrollTop ?? 0,
      held: false,
      offset: 0,
      to: index,
    };
    window.addEventListener("pointermove", onPointerMove, { capture: true, signal });
    window.addEventListener("pointerup", onPointerUp, { capture: true, signal });
    window.addEventListener("pointercancel", onPointerCancel, { capture: true, signal });
    window.addEventListener("keydown", onKeyDown, { capture: true, signal });
  }

  async function glide(change: () => void, above?: number): Promise<void> {
    const list = options.list.value;
    const reduced = prefersReducedMotion();
    const tops = reduced || list === null ? null : rememberTops(list);
    const raised =
      reduced || list === null || above === undefined ? null : (list.children[above] ?? null);
    change();
    await nextTick();
    if (tops === null) return;
    const currentList = options.list.value;
    if (currentList === null) return;
    for (const row of Array.from(currentList.children)) {
      const oldTop = tops.get(row);
      if (oldTop === undefined) continue;
      const difference = oldTop - row.getBoundingClientRect().top;
      if (Math.abs(difference) < 1) continue;
      const frames: Keyframe[] =
        row === raised
          ? [
              { transform: `translateY(${difference}px)`, zIndex: 1 },
              { transform: "none", zIndex: 1 },
            ]
          : [{ transform: `translateY(${difference}px)` }, { transform: "none" }];
      // A new glide can start while one is still running. "add" adds it to the
      // running one, so the row starts where it is on the screen.
      row.animate(
        frames,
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

  watch(options.list, (value) => {
    const current = drag.value;
    if (current === null || current.list === value) return;
    finish();
  });
  onScopeDispose(finish);

  return { rowAttrs, glide };
}
