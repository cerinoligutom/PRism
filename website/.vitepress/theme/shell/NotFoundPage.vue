<script setup lang="ts">
import { Search } from "@lucide/vue";
import { withBase } from "vitepress";

const emit = defineEmits<{ search: [] }>();
</script>

<template>
  <div class="wrap page">
    <main id="content" class="page__text">
      <div class="doc">
        <h1>This page doesn't exist</h1>
        <p>The address may be wrong, or the page has moved. Try one of these instead.</p>
        <p class="missing__links">
          <a :href="withBase('/')">Go to the home page</a>
          <a :href="withBase('/docs/install')">Read the docs</a>
        </p>
        <button class="button needs-js missing__search" type="button" @click="emit('search')">
          <Search class="i" aria-hidden="true" />
          Search the docs
        </button>
      </div>
    </main>
  </div>
</template>

<style scoped>
.missing__links {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem 1.5rem;
  margin-top: 1.5rem;
}

.missing__search {
  margin-top: 1.75rem;
  border: 0;
  font-family: inherit;
  cursor: pointer;
}
</style>
