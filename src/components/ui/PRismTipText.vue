<script setup lang="ts">
const props = defineProps<{
  /** What it's called. The text explains it. */
  title?: string | null;
  text: string;
  /** Smaller, for what's good to know as well. */
  note?: string | null;
}>();
</script>

<template>
  <span class="tip-text">
    <template v-if="props.title">
      <b class="tip-text__title">{{ props.title }}</b>{{ " " }}
    </template>
    <span class="tip-text__text">{{ props.text }}</span>
    <template v-if="props.note">
      {{ " " }}<span class="tip-text__note">{{ props.note }}</span>
    </template>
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

.tip-text__title {
  font-weight: 600;
  color: var(--text-strong);
}

.tip-text__note {
  font-size: var(--fs-11);
  color: var(--text-faint);
}
</style>
