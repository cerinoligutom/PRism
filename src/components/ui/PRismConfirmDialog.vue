<script setup lang="ts">
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismDialog from "@/components/ui/PRismDialog.vue";

interface Props {
  title: string;
  /** What the button that goes ahead says. */
  confirmLabel: string;
  variant?: "primary" | "danger";
}

withDefaults(defineProps<Props>(), { variant: "primary" });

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
    <template #footer>
      <PRismButton @click="open = false">Cancel</PRismButton>
      <PRismButton :variant="variant" @click="emit('confirm')">
        {{ confirmLabel }}
      </PRismButton>
    </template>
  </PRismDialog>
</template>
