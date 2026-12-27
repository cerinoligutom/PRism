/** Where a row lies in its list, in pixels. */
export interface RowBox {
  readonly top: number;
  readonly height: number;
}

const SCROLL_EDGE = 48;
const SCROLL_LIMIT = 600;

function gapBetween(rows: readonly RowBox[]): number {
  const first = rows[0];
  const second = rows[1];
  if (first === undefined || second === undefined) return 0;
  return second.top - (first.top + first.height);
}

/** The items with the one at `from` put at `to`. */
export function moveItem<T>(items: readonly T[], from: number, to: number): T[] {
  const next = items.slice();
  const moving = items[from];
  if (moving === undefined || items[to] === undefined || from === to) {
    return next;
  }
  next.splice(from, 1);
  next.splice(to, 0, moving);
  return next;
}

/** `offset`, but no further than to the first or the last place. */
export function limitOffset(rows: readonly RowBox[], from: number, offset: number): number {
  const row = rows[from];
  if (row === undefined) return offset;
  const first = rows[0] ?? row;
  const last = rows.at(-1) ?? row;
  const lowest = first.top - row.top;
  const highest = last.top + last.height - (row.top + row.height);
  return Math.min(highest, Math.max(lowest, offset));
}

/** The place a row takes when it's held `offset` pixels from where it lay. */
export function placeAt(rows: readonly RowBox[], from: number, offset: number): number {
  const row = rows[from];
  if (row === undefined) return from;
  if (offset < 0) {
    const top = row.top + offset;
    return rows.findIndex((other) => other.top + other.height / 2 > top);
  }
  if (offset > 0) {
    const bottom = row.top + row.height + offset;
    const stop = rows.findIndex((other) => other.top + other.height / 2 >= bottom);
    return stop < 0 ? rows.length - 1 : stop - 1;
  }
  return from;
}

/** How far the row at `index` moves aside while the one from `from` is held over `to`. */
export function roomFor(
  rows: readonly RowBox[],
  from: number,
  to: number,
  index: number,
): number {
  const held = rows[from];
  if (held === undefined || rows[to] === undefined || rows[index] === undefined) return 0;
  if (from === to || index === from) return 0;
  const step = held.height + gapBetween(rows);
  if (to > from && index > from && index <= to) return -step;
  if (to < from && index >= to && index < from) return step;
  return 0;
}

/** How fast to scroll, in pixels a second, with the pointer at `y` in a box from `top` to `bottom`. Negative is up. */
export function scrollSpeed(y: number, top: number, bottom: number): number {
  const height = bottom - top;
  if (height <= 0) return 0;
  const edge = Math.min(SCROLL_EDGE, height / 3);
  if (y <= top) return -SCROLL_LIMIT;
  if (y >= bottom) return SCROLL_LIMIT;
  if (y < top + edge) return -SCROLL_LIMIT * ((top + edge - y) / edge);
  if (y > bottom - edge) return SCROLL_LIMIT * ((y - (bottom - edge)) / edge);
  return 0;
}
