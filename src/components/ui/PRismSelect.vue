<script setup lang="ts">
import { Check, ChevronsUpDown } from "@lucide/vue";
import {
  SelectContent,
  SelectIcon,
  SelectItem,
  SelectItemIndicator,
  SelectItemText,
  SelectPortal,
  SelectRoot,
  SelectTrigger,
  SelectValue,
  SelectViewport,
} from "reka-ui";

export interface SelectOption {
  readonly value: string;
  readonly label: string;
}

interface Props {
  modelValue: string;
  options: readonly SelectOption[];
  size?: "sm" | "md";
  ariaLabel?: string;
  ariaLabelledby?: string;
  placeholder?: string;
  disabled?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  size: "md",
  placeholder: "",
  disabled: false,
});

const emit = defineEmits<{
  (event: "update:modelValue", value: string): void;
}>();

function onChange(value: unknown): void {
  if (typeof value === "string") emit("update:modelValue", value);
}
</script>

<template>
  <SelectRoot
    :model-value="modelValue"
    :disabled="props.disabled"
    @update:model-value="onChange"
  >
    <SelectTrigger
      class="select"
      :class="{ 'select--sm': props.size === 'sm' }"
      :aria-label="ariaLabel"
      :aria-labelledby="ariaLabelledby"
    >
      <SelectValue :placeholder="placeholder" />
      <SelectIcon as-child>
        <ChevronsUpDown class="icon icon--sm" aria-hidden="true" />
      </SelectIcon>
    </SelectTrigger>
    <SelectPortal>
      <SelectContent class="prism-select__content" position="popper" :side-offset="4">
        <SelectViewport>
          <SelectItem
            v-for="option in options"
            :key="option.value"
            :value="option.value"
            class="prism-select__item"
          >
            <SelectItemText>{{ option.label }}</SelectItemText>
            <SelectItemIndicator class="prism-select__indicator">
              <Check class="icon icon--sm" aria-hidden="true" />
            </SelectItemIndicator>
          </SelectItem>
        </SelectViewport>
      </SelectContent>
    </SelectPortal>
  </SelectRoot>
</template>

<style scoped>
.select {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  height: 28px;
  min-width: 128px;
  padding: 0 8px 0 10px;
  border: 1px solid var(--border-2);
  border-radius: var(--r-2);
  background: var(--bg-3);
  color: var(--text);
  font-family: var(--font-sans);
  font-size: var(--fs-12);
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
}

.select:hover:not(:disabled):not([data-disabled]) {
  background: var(--bg-4);
  border-color: var(--border-3);
}

.select:disabled,
.select[data-disabled] {
  cursor: not-allowed;
  opacity: 0.5;
}

.select--sm {
  height: 24px;
  min-width: 0;
  padding: 0 6px 0 10px;
  font-size: var(--fs-11);
}

.select .icon {
  color: var(--text-faint);
}

</style>

<!-- Reka's SelectPortal teleports the menu out of the component's DOM, so its
     classes are global for the same reason as PRismPopover and PRismTooltip. -->
<style>
.prism-select__content {
  z-index: 80;
  min-width: var(--reka-select-trigger-width);
  max-height: 280px;
  overflow: auto;
  padding: 4px;
  background: var(--bg-3);
  border: 1px solid var(--border-2);
  border-radius: var(--r-2);
  box-shadow: var(--shadow-2);
  color: var(--text);
  font-family: var(--font-sans);
  font-size: var(--fs-12);
}

.prism-select__item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 5px 8px 5px 6px;
  border-radius: var(--r-1);
  cursor: pointer;
  user-select: none;
  white-space: nowrap;
}

.prism-select__item:focus-visible {
  outline: none;
}

.prism-select__item[data-highlighted] {
  background: var(--bg-4);
  color: var(--text-strong);
}

.prism-select__indicator {
  display: inline-flex;
  align-items: center;
  color: var(--accent);
}

</style>
