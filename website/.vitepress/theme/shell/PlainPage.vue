<script setup lang="ts">
import { Content } from "vitepress";
</script>

<template>
  <main id="content" class="plain">
    <Content class="doc" />
  </main>
</template>

<style scoped>
.plain {
  width: min(100% - 2 * var(--edge), 45.5rem);
  margin-inline: auto;
  padding-block: 3rem 6rem;
}

@media (max-width: 56rem) {
  .plain {
    padding-top: 2rem;
  }
}
</style>
