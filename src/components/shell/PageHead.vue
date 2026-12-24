<script setup lang="ts">
interface Props {
  title: string;
  summary?: string;
}

const props = withDefaults(defineProps<Props>(), { summary: "" });
</script>

<template>
  <header class="page-head">
    <h1 class="page-head__title">{{ props.title }}</h1>
    <span v-if="props.summary.length > 0" class="page-head__summary">
      {{ props.summary }}
    </span>
    <div v-if="$slots.default" class="page-head__tools">
      <slot />
    </div>
  </header>
</template>

<style scoped>
.page-head {
  display: flex;
  align-items: center;
  gap: 12px;
  height: 52px;
  padding: 0 16px 0 20px;
  border-bottom: 1px solid var(--border-1);
  flex: none;
  min-width: 0;
}

.page-head__title {
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
  white-space: nowrap;
  flex: 0 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.page-head__summary {
  color: var(--text-faint);
  font-size: var(--fs-11);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  min-width: 0;
  flex: 0 1 auto;
}

.page-head__tools {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 6px;
  flex: none;
  min-width: 0;
}

@container (width < 780px) {
  .page-head__summary {
    display: none;
  }

  /* The search keeps at least 200px beside the 28px view options and their 6px gap. */
  .page-head__tools {
    flex: 1 0 234px;
    justify-content: flex-end;
  }
}
</style>
