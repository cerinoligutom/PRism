<script setup lang="ts">
interface Props {
  title: string;
}

defineProps<Props>();
</script>

<template>
  <section class="group">
    <h2 class="group__title">
      {{ title }}
      <span v-if="$slots.side" class="group__side"><slot name="side" /></span>
    </h2>
    <p v-if="$slots.text" class="group__text"><slot name="text" /></p>
    <slot />
  </section>
</template>

<style scoped>
.group {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.group__title {
  font-size: var(--fs-13);
  font-weight: 600;
  color: var(--text-strong);
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 28px;
}

.group__side {
  margin-left: auto;
  display: inline-flex;
  gap: 6px;
}

.group__text {
  margin-top: 1px;
  font-size: var(--fs-12);
  line-height: 1.5;
  color: var(--text-mute);
  text-wrap: pretty;
  max-width: 62ch;
}

.group__text :deep(code) {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text);
}
</style>
