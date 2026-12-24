<script setup lang="ts">
import { computed } from "vue";

import { titleParts } from "@/lib/title";

const props = defineProps<{
  title: string;
}>();

const parts = computed(() => titleParts(props.title));
</script>

<template>
  <template v-for="(part, index) in parts" :key="index"><code v-if="part.code" class="title__code">{{ part.text }}</code><template v-else>{{ part.text }}</template></template>
</template>

<style scoped>
.title__code {
  font-family: var(--font-mono);
  font-size: 0.92em;
  line-height: 1;
  padding: 0 4px;
  border-radius: var(--r-1);
  color: inherit;
  font-weight: inherit;
  background: color-mix(in oklab, currentColor 10%, transparent);
}
</style>
