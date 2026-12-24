<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{
  name: string;
  color: string;
}>();

const labelStyle = computed<Record<string, string>>(() => ({
  "--label": `#${props.color}`,
}));
</script>

<template>
  <span class="label" :style="labelStyle">
    <span class="label__text">{{ props.name }}</span>
  </span>
</template>

<style scoped>
.label {
  flex: none;
  display: inline-flex;
  align-items: center;
  height: 17px;
  max-width: 100%;
  padding: 0 7px;
  border: 1px solid color-mix(in oklab, var(--label) 38%, var(--border-2));
  border-radius: var(--r-pill);
  font-size: var(--fs-10);
  font-weight: 500;
  color: color-mix(in oklab, var(--label), var(--text-strong) 60%);
  background: color-mix(in oklab, var(--label) 16%, transparent);
  white-space: nowrap;
}

.label__text {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}
</style>
