<script setup lang="ts">
import { ArrowUpRight } from "@lucide/vue";
import { withBase } from "vitepress";
import { LINKS } from "../../pages";
import HomeLink from "./HomeLink.vue";
</script>

<template>
  <header class="wrap nav">
    <HomeLink class="nav__home" />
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
  margin-right: auto;
}

.nav__link {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  font-size: 0.9375rem;
  color: var(--text-mute);
  text-decoration: none;
  transition: color var(--quick) var(--settle);
}

.nav__link:hover {
  color: var(--text-strong);
}

@media (hover: hover) and (prefers-reduced-motion: no-preference) {
  .nav__link .i {
    transition: translate var(--quick) var(--settle);
  }

  .nav__link:hover .i {
    translate: 1.5px -1.5px;
  }
}

@media (prefers-reduced-motion: no-preference) {
  .nav { view-transition-name: header; }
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
