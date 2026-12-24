<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { Search, X } from "@lucide/vue";

import PRismIconButton from "@/components/ui/PRismIconButton.vue";

defineOptions({ inheritAttrs: false });

interface Props {
  modelValue: string;
  placeholder?: string;
  /** The key that focuses the search, shown at the right end. */
  hint?: string;
}

const props = withDefaults(defineProps<Props>(), {
  placeholder: "Search",
  hint: undefined,
});

const emit = defineEmits<{
  (event: "update:modelValue", value: string): void;
}>();

const inputEl = ref<HTMLInputElement | null>(null);
const local = ref(props.modelValue);
const focused = ref(false);

watch(
  () => props.modelValue,
  (value) => {
    if (value !== local.value) local.value = value;
  },
);

const hasText = computed<boolean>(() => local.value.length > 0);

function onInput(event: Event): void {
  const target = event.target;
  if (!(target instanceof HTMLInputElement)) return;
  local.value = target.value;
  emit("update:modelValue", target.value);
}

function clear(): void {
  local.value = "";
  emit("update:modelValue", "");
  inputEl.value?.focus();
}

function focus(): void {
  inputEl.value?.focus();
}

function blur(): void {
  inputEl.value?.blur();
}

defineExpose({ focus, blur });
</script>

<template>
  <div class="search">
    <Search class="icon icon--sm search__icon" aria-hidden="true" />
    <input
      ref="inputEl"
      v-bind="$attrs"
      class="input search__input"
      type="text"
      :value="local"
      :placeholder="props.placeholder"
      :aria-label="props.placeholder"
      autocomplete="off"
      spellcheck="false"
      @focus="focused = true"
      @blur="focused = false"
      @input="onInput"
      @keydown.escape.stop.prevent="blur"
    />
    <span v-if="hasText" class="search__clear">
      <PRismIconButton label="Clear the search" quiet size="sm" @click="clear">
        <X class="icon icon--sm" aria-hidden="true" />
      </PRismIconButton>
    </span>
    <kbd
      v-else-if="!focused && props.hint !== undefined"
      class="search__hint"
      aria-hidden="true"
    >
      {{ props.hint }}
    </kbd>
  </div>
</template>

<style scoped>
.search {
  position: relative;
  width: 100%;
  min-width: 0;
}

.search__icon {
  position: absolute;
  left: 9px;
  top: 7px;
  color: var(--text-faint);
  pointer-events: none;
}

.search__input {
  padding-left: 30px;
  padding-right: 30px;
}

.search__hint {
  position: absolute;
  right: 7px;
  top: 6px;
  pointer-events: none;
}

.search__clear {
  position: absolute;
  right: 2px;
  top: 2px;
  display: inline-flex;
}
</style>
