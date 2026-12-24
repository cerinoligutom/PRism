<script setup lang="ts">
interface Props {
  title: string;
  text?: string;
}

const props = defineProps<Props>();
</script>

<template>
  <div class="empty">
    <h2 class="empty__title">{{ props.title }}</h2>
    <p v-if="props.text" class="empty__text">{{ props.text }}</p>
    <slot />
  </div>
</template>

<style scoped>
.empty {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  padding: 32px 20px;
  text-align: center;
}

.empty__title {
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
}

.empty__text {
  max-width: 360px;
  font-size: var(--fs-12);
  color: var(--text-faint);
  line-height: var(--lh-body);
}
</style>
