<script setup lang="ts">
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismCallout from "@/components/ui/PRismCallout.vue";
import PRismDialog from "@/components/ui/PRismDialog.vue";

interface Props {
  title: string;
  /** What the button that goes ahead says. */
  confirmLabel: string;
  variant?: "primary" | "danger";
  /** A failure to show above the buttons. */
  error?: string | null;
  busy?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  variant: "primary",
  error: null,
  busy: false,
});

/** Esc, a click outside and Cancel close it. Confirming leaves that to the host. */
const open = defineModel<boolean>("open", { required: true });

const emit = defineEmits<{ confirm: [] }>();
</script>

<template>
  <PRismDialog v-model:open="open" :title="title">
    <template v-if="$slots.description" #description>
      <slot name="description" />
    </template>
    <slot />
    <PRismCallout
      v-if="props.error"
      variant="danger"
      class="confirm-dialog__error"
      role="alert"
    >
      {{ props.error }}
    </PRismCallout>
    <template #footer>
      <PRismButton @click="open = false">Cancel</PRismButton>
      <PRismButton
        :variant="variant"
        :disabled="props.busy"
        :aria-busy="props.busy"
        @click="emit('confirm')"
      >
        {{ confirmLabel }}
      </PRismButton>
    </template>
  </PRismDialog>
</template>

<style scoped>
.confirm-dialog__error {
  margin-top: 12px;
}
</style>
