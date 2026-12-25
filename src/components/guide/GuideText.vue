<script setup lang="ts">
import { computed } from "vue";

import { splitGuideText } from "@/lib/guide";

const props = defineProps<{
  text: string;
}>();

const parts = computed(() => splitGuideText(props.text));
</script>

<template>
  <template v-for="(part, index) in parts" :key="index">
    <b v-if="part.bold">{{ part.text }}</b><template v-else>{{ part.text }}</template>
  </template>
</template>
