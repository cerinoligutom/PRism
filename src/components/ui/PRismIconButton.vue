<script setup lang="ts">
import PRismButton from "./PRismButton.vue";
import PRismTooltip from "./PRismTooltip.vue";

/** A button with only an icon: its label is what screen readers read and what the tooltip shows. */
defineOptions({ inheritAttrs: false });

const props = withDefaults(
  defineProps<{
    label: string;
    size?: "sm" | "md";
    /** A ghost icon button that stays faint until you point at it. */
    quiet?: boolean;
    /** The key that does the same, the way people read it: "Esc", "Shift+O". */
    shortcut?: string;
  }>(),
  { size: "md", quiet: false, shortcut: undefined },
);
</script>

<template>
  <PRismTooltip :as-child="true">
    <PRismButton
      v-bind="$attrs"
      variant="ghost"
      icon
      :quiet="props.quiet"
      :size="props.size"
      :aria-label="props.label"
      :aria-keyshortcuts="props.shortcut"
    >
      <slot />
    </PRismButton>
    <template #content>
      {{ props.label }}
      <kbd v-if="props.shortcut !== undefined" class="icon-button__shortcut" aria-hidden="true">{{ props.shortcut }}</kbd>
    </template>
  </PRismTooltip>
</template>

<style>
/* Global, because a tooltip's content is moved out of its component. */
.icon-button__shortcut {
  margin-left: 6px;
}
</style>
