<script setup lang="ts">
import { Search } from "@lucide/vue";
import { withBase } from "vitepress";

const emit = defineEmits<{ search: [] }>();
</script>

<template>
  <main id="content" class="missing doc">
    <h1>This page doesn't exist</h1>
    <p class="missing__say">
      The address may be wrong, or the page has moved. Try one of these instead.
    </p>
    <nav class="missing__links" aria-label="Where to go">
      <a :href="withBase('/')">Go to the home page</a>
      <a :href="withBase('/docs/install')">Read the docs</a>
    </nav>
    <button class="button needs-js missing__search" type="button" @click="emit('search')">
      <Search class="i" aria-hidden="true" />
      Search the docs
    </button>
  </main>
</template>

<style scoped>
.missing {
  width: min(100% - 2 * var(--edge), 45.5rem);
  margin-inline: auto;
  padding-block: 3rem 6rem;
}

.missing__say {
  margin-top: 0.9rem;
  font-size: 1.0625rem;
  color: var(--text-mute);
  max-width: 36em;
}

.missing__links {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem 1.5rem;
  margin-top: 1.5rem;
  font-size: 1rem;
}

.missing__links a {
  font-weight: 560;
  color: var(--text-strong);
  text-underline-offset: 0.25em;
  text-decoration-color: var(--border-3);
}

.missing__search {
  margin-top: 1.75rem;
  border: 0;
  font-family: inherit;
  cursor: pointer;
}

@media (max-width: 56rem) {
  .missing {
    padding-top: 2rem;
  }
}
</style>
