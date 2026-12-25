<script setup lang="ts">
import { Hourglass } from "@lucide/vue";
</script>

<template>
  <span class="waiting-sign" aria-hidden="true">
    <Hourglass class="waiting-sign__icon" />
  </span>
</template>

<style scoped>
.waiting-sign {
  display: inline-flex;
  flex: none;
  width: 14px;
  height: 14px;
  color: currentColor;
}

.waiting-sign__icon {
  width: 14px;
  height: 14px;
  stroke-width: 2;
}
</style>
