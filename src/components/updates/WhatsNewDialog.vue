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
    <div class="updates-dialog__body">
      <PRismMarkdown :html="html" :fallback="fallback" />
    </div>
    <template #footer>
      <PRismButton variant="primary" @click="open = false">Close</PRismButton>
    </template>
  </PRismDialog>
</template>

<style scoped>
.updates-dialog__body {
  max-height: 60vh;
  overflow: auto;
  padding-right: 4px;
}
</style>
