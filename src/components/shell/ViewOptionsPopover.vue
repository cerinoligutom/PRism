<script setup lang="ts">
import { ref } from "vue";
import { SlidersHorizontal } from "@lucide/vue";

import SectionControls from "@/components/shell/SectionControls.vue";
import PRismIconButton from "@/components/ui/PRismIconButton.vue";
import PRismPopover from "@/components/ui/PRismPopover.vue";
import PRismSegmented from "@/components/ui/PRismSegmented.vue";
import { useSections } from "@/composables/useSections";
import { sectionName } from "@/lib/sections";
import { useAppearanceStore, type Density } from "@/stores/appearance";

const props = withDefaults(defineProps<{ showSections?: boolean }>(), {
  showSections: true,
});

const appearance = useAppearanceStore();
const sectionList = ref<HTMLElement | null>(null);
const { sections, announcement, move, setVisible } = useSections(sectionList);

const DENSITIES: readonly { value: Density; label: string }[] = [
  { value: "comfortable", label: "Comfortable" },
  { value: "compact", label: "Compact" },
];

function onDensityChange(value: string): void {
  if (value === "comfortable" || value === "compact") appearance.setDensity(value);
}
</script>

<template>
  <PRismPopover side="bottom" align="end" :as-child="true">
    <PRismIconButton label="View options">
      <SlidersHorizontal class="icon" aria-hidden="true" />
    </PRismIconButton>
    <template #content>
      <div class="view-popover">
        <div class="view-popover__group">
          <div class="view-popover__title">Density</div>
          <PRismSegmented
            :model-value="appearance.density"
            :options="DENSITIES"
            size="sm"
            aria-label="Density"
            @update:model-value="onDensityChange"
          />
        </div>

        <div v-if="props.showSections" class="view-popover__group">
          <div class="view-popover__title">Sections</div>
          <ul ref="sectionList" class="view-popover__sections">
            <li
              v-for="(setting, index) in sections"
              :key="setting.section"
              class="view-popover__row"
            >
              <span class="view-popover__name">{{ sectionName(setting.section) }}</span>
              <SectionControls
                :section="setting.section"
                :index="index"
                :total="sections.length"
                :visible="setting.visible"
                @move="move"
                @visible="setVisible"
              />
            </li>
          </ul>
          <p class="sr-only" role="status" aria-live="polite">{{ announcement }}</p>
        </div>
      </div>
    </template>
  </PRismPopover>
</template>

<style scoped>
.view-popover {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: 264px;
}

.view-popover :deep(.segmented__item) {
  flex: 1;
  justify-content: center;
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
  gap: 8px;
  min-height: 24px;
}

.view-popover__name {
  flex: 1 0 auto;
  white-space: nowrap;
  font-size: var(--fs-11);
  color: var(--text);
}
</style>
