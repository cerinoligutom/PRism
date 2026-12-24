export type LineBlock = "added" | "removed" | "none";

const BLOCKS = 5;

/** The five blocks behind the numbers of lines, as GitHub draws them. A side with lines has at least one. */
export function lineBlocks(added: number, removed: number): readonly LineBlock[] {
  const total = added + removed;
  if (total === 0) return Array.from({ length: BLOCKS }, () => "none" as const);
  const least = added > 0 ? 1 : 0;
  const most = removed > 0 ? BLOCKS - 1 : BLOCKS;
  const green = Math.min(most, Math.max(least, Math.round((added / total) * BLOCKS)));
  return Array.from({ length: BLOCKS }, (_, index) => (index < green ? "added" : "removed"));
}
