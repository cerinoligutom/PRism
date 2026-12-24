<script setup lang="ts">
import { ref, watch } from "vue";

import PRismConfirmDialog from "@/components/ui/PRismConfirmDialog.vue";
import PRismField from "@/components/ui/PRismField.vue";
import PRismInput from "@/components/ui/PRismInput.vue";

const props = withDefaults(
  defineProps<{
    title: string;
    confirmLabel: string;
    initialName: string;
    description?: string;
    placeholder?: string;
    help?: string;
    /** Says what's wrong with a name, or an empty string when it can be used. */
    check?: (name: string) => string;
  }>(),
  { description: "", placeholder: "", help: "", check: () => "" },
);

const open = defineModel<boolean>("open", { required: true });

const emit = defineEmits<{
  submit: [name: string];
}>();

const name = ref(props.initialName);
const error = ref("");

watch(
  () => open.value,
  (isOpen) => {
    if (!isOpen) return;
    name.value = props.initialName;
    error.value = "";
  },
);

watch(name, () => {
  error.value = "";
});

/** It can still be clicked while it fades out, and must not submit twice. */
function submit(): void {
  if (!open.value) return;
  const trimmed = name.value.trim();
  error.value = props.check(trimmed);
  if (error.value !== "") return;
  emit("submit", trimmed);
  open.value = false;
}
</script>

<template>
  <PRismConfirmDialog
    v-model:open="open"
    :title="props.title"
    :confirm-label="props.confirmLabel"
    @confirm="submit"
  >
    <template v-if="props.description !== ''" #description>{{ props.description }}</template>
    <PRismField label="Name" :help="props.help" :error="error">
      <template #default="{ id, describedBy, invalid }">
        <PRismInput
          v-model="name"
          :id="id"
          :aria-describedby="describedBy"
          :aria-invalid="invalid"
          :placeholder="props.placeholder"
          @keydown.enter.prevent="submit"
        />
      </template>
    </PRismField>
  </PRismConfirmDialog>
</template>
