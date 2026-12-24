import type { Row } from "@/api/types";
import { keyText, sameKey } from "@/lib/keys";

/** Where a row is in a list: the keys of the rows above it and below it. */
export interface RowPlace {
  readonly above: ReadonlySet<string>;
  readonly below: ReadonlySet<string>;
}

export function placeOf(rows: readonly Row[], index: number): RowPlace {
  const keys = rows.map((row) => keyText(row.key));
  return { above: new Set(keys.slice(0, index)), below: new Set(keys.slice(index + 1)) };
}

/**
 * The rows with `row` where it was. It goes where the fewest of the others
 * change sides, and stays where it is when that's as good. A position in the
 * list would be off by one for every row that came or went above it.
 */
export function putBack(rows: readonly Row[], row: Row, place: RowPlace): Row[] {
  const isRow = (other: Row): boolean => sameKey(other.key, row.key);
  const own = rows.findIndex(isRow);
  const result = rows.filter((other) => !isRow(other));
  let index = 0;
  let changes = 0;
  let fewest = 0;
  for (const [position, other] of result.entries()) {
    const key = keyText(other.key);
    if (place.above.has(key)) changes -= 1;
    if (place.below.has(key)) changes += 1;
    if (changes < fewest || (changes === fewest && index !== own)) {
      fewest = changes;
      index = position + 1;
    }
  }
  result.splice(index, 0, row);
  return result;
}
