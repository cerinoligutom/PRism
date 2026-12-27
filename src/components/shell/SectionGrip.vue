<script setup lang="ts">
import { computed } from "vue";
import { GripVertical } from "@lucide/vue";

import type { Section } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { sectionName } from "@/lib/sections";

defineOptions({ inheritAttrs: false });

const props = defineProps<{
  section: Section;
}>();

const emit = defineEmits<{
  step: [direction: -1 | 1];
}>();

const name = computed<string>(() => sectionName(props.section));

/** Needs the focus. On macOS a click only gives it to a button with a `tabindex`. */
function onKeydown(event: KeyboardEvent): void {
  if (event.key !== "ArrowUp" && event.key !== "ArrowDown") return;
  if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
  event.preventDefault();
  emit("step", event.key === "ArrowUp" ? -1 : 1);
}
</script>

<template>
  <PRismTooltip :as-child="true">
    <PRismButton
      v-bind="$attrs"
      variant="ghost"
      icon
      quiet
      size="sm"
      tabindex="0"
      class="sortable__grip"
      :aria-label="`Move ${name}`"
      aria-keyshortcuts="ArrowUp ArrowDown"
      :data-grip="props.section"
      @keydown="onKeydown"
    >
      <GripVertical class="icon icon--sm" aria-hidden="true" />
    </PRismButton>
    <template #content>
      Drag to move, or press <kbd aria-hidden="true">↑</kbd>{{ " " }}<kbd aria-hidden="true">↓</kbd>
    </template>
  </PRismTooltip>
</template>
