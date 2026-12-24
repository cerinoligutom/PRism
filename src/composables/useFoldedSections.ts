import { ref } from "vue";

import type { Section } from "@/api/types";
import { SECTION_ORDER } from "@/lib/sections";

const STORAGE_KEY = "prism:inbox:folded";

function isSection(value: unknown): value is Section {
  return (
    typeof value === "string" &&
    SECTION_ORDER.some((section) => section === value)
  );
}

function readFolded(): ReadonlySet<Section> {
  if (typeof window === "undefined") return new Set();
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw === null) return new Set();
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return new Set();
    return new Set(parsed.filter(isSection));
  } catch {
    return new Set();
  }
}

function writeFolded(folded: ReadonlySet<Section>): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify([...folded]));
  } catch {
    // Storage may be disabled; folding still works for this session.
  }
}

export function useFoldedSections() {
  const folded = ref<ReadonlySet<Section>>(readFolded());

  function isFolded(section: Section): boolean {
    return folded.value.has(section);
  }

  function toggle(section: Section): void {
    const next = new Set(folded.value);
    if (next.has(section)) next.delete(section);
    else next.add(section);
    folded.value = next;
    writeFolded(next);
  }

  return { folded, isFolded, toggle };
}
