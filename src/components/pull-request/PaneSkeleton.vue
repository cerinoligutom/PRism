<script setup lang="ts">
defineProps<{
  withIdentity?: boolean;
}>();
</script>

<template>
  <div class="skeleton" role="status" aria-label="Loading pull request">
    <template v-if="withIdentity">
      <span class="skeleton__block skeleton__block--title"></span>
      <span class="skeleton__block skeleton__block--meta"></span>
    </template>
    <div class="skeleton__facts">
      <span v-for="index in 4" :key="index" class="skeleton__fact"></span>
    </div>
    <div class="skeleton__jump"></div>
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
  margin-top: 16px;
  min-width: 0;
}

.skeleton__facts {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 8px;
}

.skeleton__fact {
  display: block;
  height: 64px;
  border-radius: var(--r-3);
  background: var(--bg-3);
}

.skeleton__jump {
  display: block;
  height: 30px;
  margin-top: 18px;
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

@container detail (width < 520px) {
  .skeleton__facts {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
