<script setup lang="ts">
import { ref, watch } from "vue";

import PRismConfirmDialog from "@/components/ui/PRismConfirmDialog.vue";
import PRismInput from "@/components/ui/PRismInput.vue";

const props = withDefaults(
  defineProps<{
    title: string;
    confirmLabel: string;
    initialName: string;
    description?: string;
    placeholder?: string;
  }>(),
  {
    description: "Give this view a name so you can find it again.",
    placeholder: "View name",
  },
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

function submit(): void {
  const trimmed = name.value.trim();
  if (trimmed.length === 0) {
    error.value = "Give the view a name.";
    return;
  }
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
    <template #description>{{ props.description }}</template>
    <label class="view-name-dialog__field">
      <span class="view-name-dialog__label">Name</span>
      <PRismInput
        v-model="name"
        :placeholder="props.placeholder"
        @keydown.enter.prevent="submit"
      />
    </label>
    <p v-if="error.length > 0" class="view-name-dialog__error" role="alert">
      {{ error }}
    </p>
  </PRismConfirmDialog>
</template>

<style scoped>
.view-name-dialog__field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.view-name-dialog__label {
  font-size: var(--fs-11);
  font-weight: 600;
  color: var(--text-mute);
}

.view-name-dialog__error {
  margin: 0;
  font-size: var(--fs-11);
  color: var(--danger);
}
</style>
