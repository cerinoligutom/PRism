<script setup lang="ts">
import { withBase } from "vitepress";
import PRismLogo from "@/components/ui/PRismLogo.vue";
import { data as release } from "../../data/release.data";
import { LINKS } from "../../pages";
</script>

<template>
  <footer class="foot">
    <div class="wrap foot__in">
      <a class="foot__home" :href="withBase('/')">
        <PRismLogo class="logo" />
        PRism
      </a>
      <a :href="withBase('/docs/install')">Docs</a>
      <a :href="withBase('/whats-new')">What's new</a>
      <a :href="LINKS.repository" target="_blank" rel="noreferrer">GitHub</a>
      <a :href="LINKS.report" target="_blank" rel="noreferrer">Report a bug</a>
      <span>
        {{ release.version }},
        <a :href="LINKS.licence" target="_blank" rel="noreferrer">MIT licence</a>
      </span>
    </div>
  </footer>
</template>

<style scoped>
.foot {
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

.foot a {
  color: var(--text-mute);
  text-decoration: none;
}

.foot a:hover {
  color: var(--text-strong);
}

.foot__home {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  margin-right: auto;
  font-size: 1rem;
  font-weight: 600;
  color: var(--text-strong);
  text-decoration: none;
}

.foot__home:hover {
  color: var(--text-strong);
}
</style>
