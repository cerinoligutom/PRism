<script setup lang="ts">
import StatPlaceholder from "./StatPlaceholder.vue";

defineProps<{
  withIdentity?: boolean;
}>();
</script>

<template>
  <div class="skeleton" role="status" aria-label="Loading pull request">
    <template v-if="withIdentity">
      <span class="skeleton__block skeleton__block--title"></span>
      <span class="skeleton__block skeleton__block--meta"></span>
      <div class="skeleton__gates">
        <span v-for="index in 3" :key="index" class="skeleton__gate"></span>
      </div>
      <span class="skeleton__stats-head"></span>
      <div class="skeleton__stats">
        <div class="skeleton__group">
          <StatPlaceholder v-for="index in 4" :key="`times-${index}`" />
        </div>
        <div class="skeleton__group">
          <StatPlaceholder v-for="index in 4" :key="`counts-${index}`" />
        </div>
      </div>
    </template>
    <div class="skeleton__jump">
      <span v-for="index in 4" :key="index" class="skeleton__jump-block"></span>
    </div>
    <div class="skeleton__columns">
      <div class="skeleton__column">
        <span class="skeleton__block skeleton__block--card"></span>
        <span class="skeleton__block skeleton__block--card skeleton__block--tall"></span>
      </div>
      <div class="skeleton__column">
        <span class="skeleton__block skeleton__block--card"></span>
        <span class="skeleton__block skeleton__block--card"></span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.skeleton {
  min-width: 0;
}

.skeleton__gates {
  display: grid;
  grid-template-columns: minmax(0, 1.9fr) minmax(0, 1fr) minmax(0, 1fr);
  gap: 8px;
  margin-top: 16px;
}

.skeleton__gate {
  display: block;
  height: 85px;
  border-radius: var(--r-3);
  background: var(--bg-3);
}

.skeleton__stats-head {
  display: block;
  width: 34px;
  height: 16px;
  margin: 14px 0 7px;
  border-radius: var(--r-2);
  background: var(--bg-3);
}

.skeleton__stats {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.skeleton__group {
  display: grid;
  grid-auto-flow: column;
  grid-auto-columns: minmax(0, 1fr);
  gap: 8px;
  min-width: 0;
}

.skeleton__jump {
  display: flex;
  align-items: center;
  gap: 10px;
  height: 41px;
  margin: 16px calc(var(--bar) - 20px) 0 -20px;
  padding: 0 12px;
  border-bottom: 1px solid var(--border-1);
}

.skeleton__jump-block {
  display: block;
  width: 64px;
  height: 14px;
  border-radius: var(--r-2);
  background: var(--bg-3);
}

.skeleton__columns {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 22px;
  margin-top: 22px;
}

.skeleton__column {
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-width: 0;
}

.skeleton__block {
  display: block;
  border-radius: var(--r-3);
  background: var(--bg-3);
}

.skeleton__block--title {
  height: 24px;
  width: 70%;
}

.skeleton__block--meta {
  height: 16px;
  width: 50%;
  margin-top: 10px;
}

.skeleton__block--card {
  height: 150px;
}

.skeleton__block--tall {
  height: 220px;
}

@container detail (width < 569px) {
  .skeleton__gates {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .skeleton__gates > :first-child {
    grid-column: 1 / -1;
  }

  .skeleton__stats {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
    align-items: stretch;
  }

  .skeleton__group {
    display: flex;
    flex-direction: column;
    gap: 0;
    min-width: 0;
    /* Four lines, so the boxes match the loaded groups. */
    min-height: 116px;
    padding: 5px 11px;
    border: 1px solid var(--border-1);
    border-radius: var(--r-3);
    background: var(--bg-2);
  }
}
</style>
