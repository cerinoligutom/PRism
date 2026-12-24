<script setup lang="ts">
import { useTemplateRef } from "vue";

import PRismSearch from "@/components/ui/PRismSearch.vue";
import { focusTitle, pageRowElements, titleForRow } from "@/lib/rowElements";

const props = withDefaults(
  defineProps<{
    modelValue: string;
    placeholder?: string;
  }>(),
  { placeholder: "Search or filter" },
);

const emit = defineEmits<{
  "update:modelValue": [value: string];
}>();

const search = useTemplateRef<InstanceType<typeof PRismSearch>>("search");

function focus(): void {
  search.value?.focus();
}

function blur(): void {
  search.value?.blur();
}

function toFirstRow(event: KeyboardEvent): void {
  if (event.isComposing) return;
  const row = pageRowElements()[0];
  const title = row === undefined ? null : titleForRow(row);
  if (title === null) return;
  event.preventDefault();
  focusTitle(title);
}

defineExpose({ focus, blur });
</script>

<template>
  <div class="search-field">
    <PRismSearch
      ref="search"
      :model-value="props.modelValue"
      :placeholder="props.placeholder"
      hint="/"
      data-search-input
      @update:model-value="(value) => emit('update:modelValue', value)"
      @keydown.down.exact="toFirstRow"
      @keydown.enter.exact="toFirstRow"
    />
  </div>
</template>

<style scoped>
.search-field {
  width: 240px;
  min-width: 0;
}

@container list (width < 780px) {
  .search-field {
    flex: 1 1 auto;
    width: auto;
  }
}
</style>
