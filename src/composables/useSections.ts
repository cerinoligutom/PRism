import { computed, nextTick, ref, type Ref } from "vue";

import type { Section, SectionSetting } from "@/api/types";
import { useReorder } from "@/composables/useReorder";
import { moveFocus } from "@/lib/focus";
import { moveItem } from "@/lib/reorder";
import {
  isDefaultSectionOrder,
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

  function grip(section: Section | undefined): HTMLButtonElement | null {
    if (section === undefined) return null;
    return (
      container.value?.querySelector<HTMLButtonElement>(`button[data-grip="${section}"]`) ??
      null
    );
  }

  async function place(section: Section, target: number): Promise<void> {
    const current = sections.value;
    const index = current.findIndex((item) => item.section === section);
    if (index < 0 || target < 0 || target >= current.length || target === index) return;
    const next = moveItem(current, index, target);
    announcement.value = movedSectionAnnouncement(next, section);
    void settings.save({ sections: next });
    await nextTick();
    moveFocus(grip(section));
  }

  const { rowAttrs, glide } = useReorder({
    list: container,
    move: (from, to) => {
      const section = sections.value[from]?.section;
      if (section !== undefined) void place(section, to);
    },
  });

  async function step(section: Section, direction: -1 | 1): Promise<void> {
    const current = sections.value;
    const index = current.findIndex((item) => item.section === section);
    const target = index + direction;
    if (index < 0 || target < 0 || target >= current.length) return;
    await place(section, target);
  }

  function setVisible(section: Section, visible: boolean): void {
    void settings.save({
      sections: setSectionVisible(sections.value, section, visible),
    });
  }

  async function reset(): Promise<void> {
    await glide(() => {
      void settings.save({ sections: resetSectionOrder(sections.value) });
      announcement.value = "Sections are back in the usual order";
    });
    moveFocus(grip(sections.value[0]?.section));
  }

  return { sections, defaultOrder, announcement, rowAttrs, step, setVisible, reset };
}
