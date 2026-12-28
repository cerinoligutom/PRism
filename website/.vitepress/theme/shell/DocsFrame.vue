<script setup lang="ts">
import { computed } from "vue";
import { Content, useData } from "vitepress";
import OnThisPage from "./OnThisPage.vue";
import PrevNext from "./PrevNext.vue";
import SiteSidebar from "./SiteSidebar.vue";
import { activeDoc } from "./docs";

const { page } = useData();
const group = computed(() => activeDoc(page.value.relativePath)?.group);
</script>

<template>
  <div class="page">
    <SiteSidebar class="page__side" />
    <main id="content" class="page__text">
      <p v-if="group !== undefined" class="doc__path">{{ group }}</p>
      <Content class="doc" />
      <PrevNext />
    </main>
    <OnThisPage class="page__here" />
  </div>
</template>

<style scoped>
.page {
  display: grid;
  grid-template-columns: 15rem minmax(0, 1fr) 11.5rem;
  gap: 3rem;
  width: min(100% - 2 * var(--edge), 78rem);
  margin-inline: auto;
  padding-block: 3rem 6rem;
}

.page__text {
  min-width: 0;
}

.doc__path {
  margin-bottom: 0.6rem;
  font-size: 0.9375rem;
  color: var(--text-faint);
}

@media (max-width: 74rem) {
  .page {
    grid-template-columns: 14rem minmax(0, 1fr);
  }

  .page__here {
    display: none;
  }
}

@media (max-width: 56rem) {
  .page {
    grid-template-columns: minmax(0, 1fr);
    padding-top: 2rem;
  }

  .page__side {
    display: none;
  }
}
</style>
