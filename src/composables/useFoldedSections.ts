import { ref, type Ref } from "vue";

import type { Section } from "@/api/types";
import { SECTION_ORDER } from "@/lib/sections";

const SECTIONS_STORAGE_KEY = "prism:inbox:folded";
const REPOSITORIES_STORAGE_KEY = "prism:lists:folded";
const MAX_FOLDED_REPOSITORIES = 200;

function isSection(value: unknown): value is Section {
  return (
    typeof value === "string" &&
    SECTION_ORDER.some((section) => section === value)
  );
}

function isRepository(value: unknown): value is string {
  return typeof value === "string" && value.length > 0;
}

interface FoldedStorage<T extends string> {
  readonly key: string;
  readonly isValue: (value: unknown) => value is T;
  readonly limit?: number;
}

function cap<T>(values: Iterable<T>, limit: number | undefined): T[] {
  const list = [...values];
  if (limit === undefined || list.length <= limit) return list;
  return list.slice(list.length - limit);
}

function readFolded<T extends string>(storage: FoldedStorage<T>): ReadonlySet<T> {
  if (typeof window === "undefined") return new Set();
  try {
    const raw = window.localStorage.getItem(storage.key);
    if (raw === null) return new Set();
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return new Set();
    const valid = parsed.filter(storage.isValue);
    return new Set(cap(valid, storage.limit));
  } catch {
    return new Set();
  }
}

function writeFolded<T extends string>(
  storage: FoldedStorage<T>,
  folded: ReadonlySet<T>,
): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(
      storage.key,
      JSON.stringify(cap(folded, storage.limit)),
    );
  } catch {
    // Storage may be disabled; folding still works for this session.
  }
}

function useFoldedValues<T extends string>(
  storage: FoldedStorage<T>,
): {
  folded: Readonly<Ref<ReadonlySet<T>>>;
  isFolded: (value: T) => boolean;
  toggle: (value: T) => void;
} {
  const folded = ref<ReadonlySet<T>>(readFolded(storage));

  function isFolded(value: T): boolean {
    return folded.value.has(value);
  }

  function toggle(value: T): void {
    const next = new Set(folded.value);
    if (next.has(value)) next.delete(value);
    else next.add(value);
    const limited = new Set(cap(next, storage.limit));
    folded.value = limited;
    writeFolded(storage, limited);
  }

  return { folded, isFolded, toggle };
}

export function useFoldedSections() {
  return useFoldedValues<Section>({
    key: SECTIONS_STORAGE_KEY,
    isValue: isSection,
  });
}

export function useFoldedRepositories() {
  return useFoldedValues<string>({
    key: REPOSITORIES_STORAGE_KEY,
    isValue: isRepository,
    limit: MAX_FOLDED_REPOSITORIES,
  });
}
