<script setup lang="ts">
import { RadioGroupItem, RadioGroupRoot } from "reka-ui";

export interface SegmentedOption {
  readonly value: string;
  readonly label: string;
}

interface Props {
  modelValue: string;
  options: readonly SegmentedOption[];
  size?: "sm" | "md";
  ariaLabel?: string;
}

const props = withDefaults(defineProps<Props>(), { size: "md" });

const emit = defineEmits<{
  (event: "update:modelValue", value: string): void;
}>();

function onChange(value: unknown): void {
  if (typeof value === "string") emit("update:modelValue", value);
}
</script>

<template>
  <RadioGroupRoot
    class="segmented"
    :class="{ 'segmented--sm': props.size === 'sm' }"
    :model-value="modelValue"
    :aria-label="ariaLabel"
    @update:model-value="onChange"
  >
    <RadioGroupItem
      v-for="option in options"
      :key="option.value"
      :value="option.value"
      class="segmented__item"
      :class="{ active: option.value === modelValue }"
    >
      <span>{{ option.label }}</span>
    </RadioGroupItem>
  </RadioGroupRoot>
</template>
