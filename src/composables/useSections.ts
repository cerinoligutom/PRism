import { computed, nextTick, ref, type Ref } from "vue";

import type { Section, SectionSetting } from "@/api/types";
import { moveFocus } from "@/lib/focus";
import {
  isDefaultSectionOrder,
  moveSection,
  movedSectionAnnouncement,
  resetSectionOrder,
  setSectionVisible,
} from "@/lib/settingsChoices";
import { useSettingsStore } from "@/stores/settings";

/** Moving, hiding and resetting the inbox sections, shared by Settings and the view options. */
export function useSections(container: Ref<HTMLElement | null>) {
  const settings = useSettingsStore();
  const announcement = ref("");
  const sections = computed<readonly SectionSetting[]>(() => settings.settings.sections);
  const defaultOrder = computed<boolean>(() => isDefaultSectionOrder(sections.value));

  function arrow(section: Section, direction: "up" | "down"): HTMLButtonElement | null {
    return (
      container.value?.querySelector<HTMLButtonElement>(
        `button[data-section="${section}"][data-dir="${direction}"]`,
      ) ?? null
    );
  }

  async function move(section: Section, direction: -1 | 1): Promise<void> {
    const current = sections.value;
    const index = current.findIndex((item) => item.section === section);
    const target = index + direction;
    if (index < 0 || target < 0 || target >= current.length) return;
    const next = moveSection(current, section, direction);
    announcement.value = movedSectionAnnouncement(next, section);
    void settings.save({ sections: next });
    await nextTick();
    moveFocus(arrow(section, direction === -1 ? "up" : "down"));
  }

  function setVisible(section: Section, visible: boolean): void {
    void settings.save({
      sections: setSectionVisible(sections.value, section, visible),
    });
  }

  async function reset(): Promise<void> {
    void settings.save({ sections: resetSectionOrder(sections.value) });
    announcement.value = "Sections are back in the usual order";
    await nextTick();
    moveFocus(container.value?.querySelector<HTMLButtonElement>('button[data-dir="down"]'));
  }

  return { sections, defaultOrder, announcement, move, setVisible, reset };
}
