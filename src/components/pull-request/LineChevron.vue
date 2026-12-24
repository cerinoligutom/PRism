<script setup lang="ts">
import { ChevronDown, ChevronRight } from "@lucide/vue";

defineProps<{
  open: boolean;
}>();
</script>

<template>
  <ChevronDown v-if="open" class="line-chevron" aria-hidden="true" />
  <ChevronRight v-else class="line-chevron" aria-hidden="true" />
</template>

<style scoped>
.line-chevron {
  flex: none;
  width: 12px;
  height: 12px;
  color: var(--text-faint);
}
</style>
