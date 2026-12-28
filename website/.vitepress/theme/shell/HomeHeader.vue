<script setup lang="ts">
import { withBase } from "vitepress";
import { ArrowUpRight } from "@lucide/vue";
import PRismLogo from "@/components/ui/PRismLogo.vue";
import { LINKS } from "../../pages";
</script>

<template>
  <header class="wrap nav">
    <a class="nav__home" :href="withBase('/')">
      <PRismLogo class="logo" />
      PRism
    </a>
    <a class="nav__link" :href="withBase('/docs/install')">Docs</a>
    <a class="nav__link nav__link--extra" :href="withBase('/whats-new')">What's new</a>
    <a
      class="nav__link nav__link--extra"
      :href="LINKS.repository"
      target="_blank"
      rel="noreferrer"
    >
      GitHub
      <ArrowUpRight class="i" aria-hidden="true" />
    </a>
    <a class="button button--small" href="#get">Download</a>
  </header>
</template>

<style scoped>
.nav {
  display: flex;
  align-items: center;
  gap: 2rem;
  height: 4.75rem;
}

.nav__home {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  margin-right: auto;
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--text-strong);
  text-decoration: none;
}

.nav__link {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  font-size: 0.9375rem;
  color: var(--text-mute);
  text-decoration: none;
}

.nav__link:hover {
  color: var(--text-strong);
}

@media (max-width: 40rem) {
  .nav {
    gap: 1.1rem;
    height: 4rem;
  }

  .nav__link--extra {
    display: none;
  }
}
</style>
