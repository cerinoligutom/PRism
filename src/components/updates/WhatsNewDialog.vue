<script setup lang="ts">
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismDialog from "@/components/ui/PRismDialog.vue";
import PRismMarkdown from "@/components/ui/PRismMarkdown.vue";

interface Props {
  title: string;
  html: string;
  fallback?: string;
}

withDefaults(defineProps<Props>(), { fallback: "No content." });

const open = defineModel<boolean>("open", { required: true });
</script>

<template>
  <PRismDialog v-model:open="open" :title="title">
    <div class="updates-dialog__body" role="region" :aria-label="title" tabindex="0">
      <PRismMarkdown :html="html" :fallback="fallback" />
    </div>
    <template #footer>
      <PRismButton @click="open = false">Close</PRismButton>
    </template>
  </PRismDialog>
</template>

<style scoped>
.updates-dialog__body {
  max-height: 60vh;
  overflow: auto;
  padding-right: 4px;
}

.updates-dialog__body :deep(h2) {
  font-size: var(--fs-13);
}

.updates-dialog__body :deep(h3) {
  font-size: var(--fs-12);
}
</style>
