<script setup lang="ts">
import PRismButton from "@/components/ui/PRismButton.vue";
</script>

<template>
  <PRismButton class="ghost-button" variant="ghost" size="sm">
    <slot />
  </PRismButton>
</template>

<style scoped>
.ghost-button {
  margin-left: -8px;
  font-variant-numeric: tabular-nums;
}
</style>
