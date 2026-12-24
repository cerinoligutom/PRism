<script setup lang="ts">
import type { Component } from "vue";
import { RadioGroupItem, RadioGroupRoot } from "reka-ui";

export interface SegmentedOption {
  readonly value: string;
  readonly label: string;
  readonly icon?: Component;
}

interface Props {
  modelValue: string;
  options: readonly SegmentedOption[];
  ariaLabel?: string;
}

defineProps<Props>();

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
      <component
        :is="option.icon"
        v-if="option.icon"
        class="icon icon--xs"
        aria-hidden="true"
      />
      <span>{{ option.label }}</span>
    </RadioGroupItem>
  </RadioGroupRoot>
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

.icon--xs {
  width: 12px;
  height: 12px;
  stroke-width: 2.5;
}
</style>
