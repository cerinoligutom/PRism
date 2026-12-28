<script setup lang="ts">
import { withBase } from "vitepress";
import { data as release } from "../../data/release.data";
import { LINKS } from "../../pages";
import HomeLink from "./HomeLink.vue";
</script>

<template>
  <footer class="foot">
    <div class="wrap foot__in">
      <HomeLink class="foot__home" />
      <a class="foot__link" :href="withBase('/docs/install')">Docs</a>
      <a class="foot__link" :href="withBase('/whats-new')">What's new</a>
      <a class="foot__link" :href="LINKS.repository" target="_blank" rel="noreferrer">GitHub</a>
      <a class="foot__link" :href="LINKS.report" target="_blank" rel="noreferrer">Report a bug</a>
      <span>
        {{ release.version }},
        <a class="foot__licence" :href="LINKS.licence" target="_blank" rel="noreferrer">MIT licence</a>
      </span>
    </div>
  </footer>
</template>

<style scoped>
/* At the bottom of the window when the page is shorter than that. */
.foot {
  position: sticky;
  top: 100dvh;
  margin-top: clamp(6rem, 10vw, 9rem);
  padding-block: 2.25rem 3rem;
  border-top: 1px solid var(--border-1);
  font-size: 0.9375rem;
  color: var(--text-faint);
}

.foot__in {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 1rem 2rem;
}

.foot__link {
  color: var(--text-mute);
  text-decoration: none;
  transition: color var(--quick) var(--settle);
}

.foot__link:hover,
.foot__licence:hover {
  color: var(--text-strong);
}

.foot__licence {
  text-underline-offset: 0.2em;
  transition: color var(--quick) var(--settle);
}

.foot .foot__home {
  margin-right: auto;
  font-size: 1rem;
}
</style>
