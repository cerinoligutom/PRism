<script setup lang="ts">
interface Props {
  modelValue: string;
  placeholder?: string;
  type?: "text" | "password";
  autocomplete?: string;
  disabled?: boolean;
  spellcheck?: boolean;
  id?: string;
}

withDefaults(defineProps<Props>(), {
  type: "text",
  disabled: false,
  spellcheck: true,
});

const emit = defineEmits<{
  (event: "update:modelValue", value: string): void;
}>();

function onInput(e: Event): void {
  const target = e.target as HTMLInputElement;
  emit("update:modelValue", target.value);
}
</script>

<template>
  <input
    :id="id"
    class="input"
    :value="modelValue"
    :type="type"
    :placeholder="placeholder"
    :autocomplete="autocomplete"
    :disabled="disabled"
    :spellcheck="spellcheck"
    @input="onInput"
  />
</template>
