<script setup lang="ts">
import { computed } from "vue";
import { ArrowDown, ArrowUp } from "@lucide/vue";

import type { Section } from "@/api/types";
import PRismIconButton from "@/components/ui/PRismIconButton.vue";
import PRismSwitch from "@/components/ui/PRismSwitch.vue";
import { sectionName } from "@/lib/sections";

interface Props {
  section: Section;
  index: number;
  total: number;
  visible: boolean;
}

const props = defineProps<Props>();

const emit = defineEmits<{
  move: [section: Section, direction: -1 | 1];
  visible: [section: Section, value: boolean];
}>();

const name = computed<string>(() => sectionName(props.section));
</script>

<template>
  <span class="section-controls">
    <PRismIconButton
      size="sm"
      quiet
      :aria-disabled="props.index === 0 || undefined"
      :label="`Move ${name} up`"
      :data-section="props.section"
      data-dir="up"
      @click="emit('move', props.section, -1)"
    >
      <ArrowUp class="icon icon--sm" aria-hidden="true" />
    </PRismIconButton>
    <PRismIconButton
      size="sm"
      quiet
      :aria-disabled="props.index === props.total - 1 || undefined"
      :label="`Move ${name} down`"
      :data-section="props.section"
      data-dir="down"
      @click="emit('move', props.section, 1)"
    >
      <ArrowDown class="icon icon--sm" aria-hidden="true" />
    </PRismIconButton>
    <PRismSwitch
      :model-value="props.visible"
      :aria-label="`Show ${name}`"
      @update:model-value="(value) => emit('visible', props.section, value)"
    />
  </span>
</template>

<style scoped>
.section-controls {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.section-controls :deep(.toggle) {
  margin-left: 6px;
}
</style>
