<template>
  <span class="stat-placeholder" aria-hidden="true"></span>
</template>

<style scoped>
.stat-placeholder {
  display: block;
  min-width: 0;
  height: 79px;
  border-radius: var(--r-3);
  background: var(--bg-3);
}

@container detail (width < 569px) {
  .stat-placeholder {
    height: 26px;
    border-radius: var(--r-2);
  }
}
</style>
