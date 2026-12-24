<script setup lang="ts">
import { computed } from "vue";
import { ChevronDown, ChevronUp, SlidersHorizontal } from "@lucide/vue";

import type { Section, SectionSetting } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismCheckbox from "@/components/ui/PRismCheckbox.vue";
import PRismPopover from "@/components/ui/PRismPopover.vue";
import { sectionName } from "@/lib/sections";
import { useAppearanceStore, type Density } from "@/stores/appearance";
import { useSettingsStore } from "@/stores/settings";

const props = withDefaults(defineProps<{ showSections?: boolean }>(), {
  showSections: true,
});

const appearance = useAppearanceStore();
const settings = useSettingsStore();

const sections = computed<readonly SectionSetting[]>(() => settings.settings.sections);

const DENSITIES: readonly { value: Density; label: string }[] = [
  { value: "comfortable", label: "Comfortable" },
  { value: "compact", label: "Compact" },
];

function saveSections(next: readonly SectionSetting[]): void {
  void settings.save({ sections: next.map((setting) => ({ ...setting })) });
}

function setVisible(section: Section, visible: boolean): void {
  saveSections(
    sections.value.map((setting) =>
      setting.section === section ? { ...setting, visible } : { ...setting },
    ),
  );
}

function move(index: number, direction: -1 | 1): void {
  const target = index + direction;
  if (target < 0 || target >= sections.value.length) return;
  const next = sections.value.map((setting) => ({ ...setting }));
  const item = next[index];
  const other = next[target];
  if (item === undefined || other === undefined) return;
  next[index] = other;
  next[target] = item;
  saveSections(next);
}
</script>

<template>
  <PRismPopover side="bottom" align="end" :as-child="true">
    <PRismButton variant="ghost" icon aria-label="View options">
      <SlidersHorizontal class="icon" aria-hidden="true" />
    </PRismButton>
    <template #content>
      <div class="view-popover">
        <div class="view-popover__group">
          <div class="view-popover__title">Density</div>
          <div class="segmented" role="group" aria-label="Density">
            <button
              v-for="option in DENSITIES"
              :key="option.value"
              type="button"
              :class="{ active: appearance.density === option.value }"
              :aria-pressed="appearance.density === option.value"
              @click="appearance.setDensity(option.value)"
            >
              {{ option.label }}
            </button>
          </div>
        </div>

        <div v-if="props.showSections" class="view-popover__group">
          <div class="view-popover__title">Sections</div>
          <ul class="view-popover__sections">
            <li
              v-for="(setting, index) in sections"
              :key="setting.section"
              class="view-popover__row"
            >
              <PRismCheckbox
                :model-value="setting.visible"
                :aria-label="`Show ${sectionName(setting.section)}`"
                @update:model-value="(value) => setVisible(setting.section, value)"
              />
              <span class="view-popover__name">{{ sectionName(setting.section) }}</span>
              <button
                type="button"
                class="view-popover__move"
                :aria-label="`Move ${sectionName(setting.section)} up`"
                :disabled="index === 0"
                @click="move(index, -1)"
              >
                <ChevronUp class="view-popover__move-icon" aria-hidden="true" />
              </button>
              <button
                type="button"
                class="view-popover__move"
                :aria-label="`Move ${sectionName(setting.section)} down`"
                :disabled="index === sections.length - 1"
                @click="move(index, 1)"
              >
                <ChevronDown class="view-popover__move-icon" aria-hidden="true" />
              </button>
            </li>
          </ul>
        </div>
      </div>
    </template>
  </PRismPopover>
</template>

<style scoped>
.icon {
  width: 16px;
  height: 16px;
  flex: none;
  stroke: currentColor;
  fill: none;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.view-popover {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: 230px;
}

.view-popover__group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.view-popover__title {
  font-size: var(--fs-10);
  font-weight: 600;
  color: var(--text-faint);
}

.view-popover__sections {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.view-popover__row {
  display: flex;
  align-items: center;
  gap: 7px;
  min-height: 24px;
}

.view-popover__name {
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: var(--fs-11);
  color: var(--text);
}

.view-popover__move {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 22px;
  padding: 0;
  border: 0;
  border-radius: var(--r-1);
  background: transparent;
  color: var(--text-faint);
  cursor: pointer;
}

.view-popover__move:hover:not(:disabled) {
  background: var(--bg-4);
  color: var(--text);
}

.view-popover__move:disabled {
  opacity: 0.35;
  cursor: default;
}

.view-popover__move-icon {
  width: 14px;
  height: 14px;
}
</style>
