<script setup lang="ts">
import { ref, watch } from "vue";
import { Search } from "@lucide/vue";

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

const inputEl = ref<HTMLInputElement | null>(null);
const local = ref(props.modelValue);

watch(
  () => props.modelValue,
  (value) => {
    if (value !== local.value) local.value = value;
  },
);

function onInput(event: Event): void {
  const target = event.target;
  if (!(target instanceof HTMLInputElement)) return;
  local.value = target.value;
  emit("update:modelValue", target.value);
}

function focus(): void {
  inputEl.value?.focus();
  inputEl.value?.select();
}

function blur(): void {
  inputEl.value?.blur();
}

defineExpose({ focus, blur });
</script>

<template>
  <div class="search">
    <Search class="icon icon--sm" aria-hidden="true" />
    <input
      ref="inputEl"
      class="input search__input"
      type="text"
      data-search-input
      :placeholder="props.placeholder"
      :aria-label="props.placeholder"
      :value="local"
      autocomplete="off"
      spellcheck="false"
      @input="onInput"
      @keydown.escape.stop.prevent="blur"
    />
    <kbd aria-hidden="true">/</kbd>
  </div>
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

.icon--sm {
  width: 14px;
  height: 14px;
}

.search {
  position: relative;
  width: 240px;
}

.search .icon {
  position: absolute;
  left: 9px;
  top: 7px;
  color: var(--text-faint);
}

.search__input {
  padding-left: 30px;
  padding-right: 30px;
}

.search kbd {
  position: absolute;
  right: 7px;
  top: 6px;
  pointer-events: none;
}

@container list (width < 780px) {
  .search {
    width: 100%;
  }
}
</style>
