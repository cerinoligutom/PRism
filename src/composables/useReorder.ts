import { nextTick, onScopeDispose, shallowRef, watch, type Ref } from "vue";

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
  if (event.pointerType === "touch") return handle !== null;
  const control = target.closest(CONTROL_SELECTOR);
  return control === null || control === handle;
}

/** Dragging the rows of a list into another order. */
export function useReorder(options: ReorderOptions): {
  /** What each row needs, for `v-bind`: classes, `style` and `onPointerdown`. */
  rowAttrs(index: number): RowAttrs;
  /** Runs `change` and lets every row glide from where it was to where it is then. */
  glide(change: () => void): Promise<void>;
} {
  const drag = shallowRef<DragState | null>(null);
  let listening = false;
  let frame: number | null = null;
  let lastFrameTime: number | null = null;

  function scrollDelta(state: DragState): number {
    if (state.scroller === null) return 0;
    return state.scroller.scrollTop - state.startScrollTop;
  }

  function offsetFor(state: DragState, y: number): number {
    return limitOffset(state.rows, state.from, y - state.startY + scrollDelta(state));
  }

  function finish(): void {
    const current = drag.value;
    unlisten();
    stopFrames();
    drag.value = null;
    if (current !== null) document.documentElement.classList.remove("is-grabbing");
  }

  function unlisten(): void {
    if (!listening) return;
    listening = false;
    window.removeEventListener("pointermove", onPointerMove, true);
    window.removeEventListener("pointerup", onPointerUp, true);
    window.removeEventListener("pointercancel", onPointerCancel, true);
    window.removeEventListener("keydown", onKeyDown, true);
  }

  function listen(): void {
    if (listening) return;
    listening = true;
    window.addEventListener("pointermove", onPointerMove, true);
    window.addEventListener("pointerup", onPointerUp, true);
    window.addEventListener("pointercancel", onPointerCancel, true);
    window.addEventListener("keydown", onKeyDown, true);
  }

  function stopFrames(): void {
    if (frame !== null) {
      window.cancelAnimationFrame(frame);
      frame = null;
    }
    lastFrameTime = null;
  }

  function startFrames(state: DragState): void {
    if (frame !== null || state.scroller === null) return;
    lastFrameTime = null;
    frame = window.requestAnimationFrame(onFrame);
  }

  function scrollFor(state: DragState, dt: number): void {
    const scroller = state.scroller;
    if (scroller === null) return;
    const box = scroller.getBoundingClientRect();
    const listRect = state.list.getBoundingClientRect();
    const speed = scrollSpeed(state.y, box.top, box.bottom);
    if (speed === 0) return;
    const requested = (speed * dt) / 1000;
    const before = scroller.scrollTop;
    if (requested > 0) {
      const room = Math.max(0, listRect.bottom - box.bottom);
      const limit = Math.max(0, scroller.scrollHeight - scroller.clientHeight - before);
      const delta = Math.min(requested, room, limit);
      if (delta > 0) scroller.scrollTop = before + delta;
      return;
    }
    const room = Math.max(0, box.top - listRect.top);
    const limit = Math.max(0, before);
    const delta = Math.min(-requested, room, limit);
    if (delta > 0) scroller.scrollTop = before - delta;
  }

  function onFrame(time: number): void {
    frame = null;
    const current = drag.value;
    if (current === null || !current.held || current.scroller === null) return;
    const dt =
      lastFrameTime === null ? 0 : Math.min(FRAME_MS, Math.max(0, time - lastFrameTime));
    lastFrameTime = time;
    if (dt > 0) scrollFor(current, dt);
    const offset = offsetFor(current, current.y);
    const to = placeAt(current.rows, current.from, offset);
    if (offset !== current.offset || to !== current.to) {
      drag.value = { ...current, offset, to };
    }
    frame = window.requestAnimationFrame(onFrame);
  }

  function cancel(): void {
    const current = drag.value;
    if (current === null) return;
    if (!current.held) {
      finish();
      return;
    }
    void glide(finish);
  }

  function onKeyDown(event: KeyboardEvent): void {
    if (event.key !== "Escape") return;
    const current = drag.value;
    if (current === null || !current.held) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    cancel();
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
      startFrames(next);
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
    });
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
    listen();
  }

  async function glide(change: () => void): Promise<void> {
    const tops = prefersReducedMotion() ? null : rememberTops(options.list.value);
    change();
    await nextTick();
    if (tops === null) return;
    const list = options.list.value;
    if (list === null) return;
    for (const row of Array.from(list.children)) {
      const oldTop = tops.get(row);
      if (oldTop === undefined) continue;
      const difference = oldTop - row.getBoundingClientRect().top;
      if (Math.abs(difference) < 1) continue;
      if (typeof row.animate !== "function") continue;
      row.animate(
        [{ transform: `translateY(${difference}px)` }, { transform: "none" }],
        { duration: GLIDE_MS, easing: "ease-out" },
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
