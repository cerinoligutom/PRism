<script setup lang="ts">
import { computed, useId } from "vue";

interface Props {
  label: string;
  help?: string;
  error?: string | null;
}

const props = withDefaults(defineProps<Props>(), {
  help: "",
  error: null,
});

const id = `field-${useId()}`;

const hasError = computed<boolean>(
  () => props.error !== null && props.error.length > 0,
);
const invalid = computed<boolean>(() => hasError.value);
const describedBy = computed<string | undefined>(() => {
  if (hasError.value) return `${id}-error`;
  if (props.help.length > 0) return `${id}-help`;
  return undefined;
});
</script>

<template>
  <div class="field">
    <label class="field__label" :for="id">{{ props.label }}</label>
    <slot :id="id" :describedBy="describedBy" :invalid="invalid" />
    <p v-if="hasError" :id="`${id}-error`" class="field__error" role="alert">
      {{ props.error }}
    </p>
    <p v-else-if="props.help.length > 0" :id="`${id}-help`" class="field__help">
      {{ props.help }}
    </p>
  </div>
</template>

<style scoped>
.field {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.field__label {
  font-size: var(--fs-12);
  font-weight: 500;
  color: var(--text);
}

.field__help,
.field__error {
  font-size: var(--fs-11);
  line-height: 1.45;
}

.field__help {
  color: var(--text-faint);
}

.field__error {
  color: var(--danger);
}
</style>
