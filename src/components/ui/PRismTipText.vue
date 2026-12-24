<script setup lang="ts">
import { computed } from "vue";

const props = withDefaults(
  defineProps<{
    text: string;
    note?: string | null;
  }>(),
  { note: null },
);

const hasNote = computed(() => props.note !== null && props.note !== "");
</script>

<template>
  <span class="tip-text">
    <span class="tip-text__text">{{ props.text }}</span>
    <span v-if="hasNote" class="tip-text__note">{{ props.note }}</span>
  </span>
</template>

<style scoped>
.tip-text {
  display: flex;
  flex-direction: column;
  gap: 3px;
  font-size: var(--fs-12);
  line-height: 1.5;
  color: var(--text);
  white-space: normal;
}

.tip-text__note {
  font-size: var(--fs-11);
  color: var(--text-faint);
}
</style>
