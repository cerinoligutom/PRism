<script setup lang="ts">
import { ArrowUpRight } from "@lucide/vue";
import { withBase } from "vitepress";
import { LINKS } from "../../pages";
import HomeLink from "./HomeLink.vue";
import ThemeSwitch from "./ThemeSwitch.vue";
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
    <ThemeSwitch />
    <a class="button button--small" href="#get">Download</a>
  </header>
</template>

<style scoped>
.nav {
  --header-height: 4.75rem;
  display: flex;
  align-items: center;
  gap: 2rem;
  height: 4.75rem;
}

.nav__home {
  flex: none;
  margin-right: auto;
}

.nav__link {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  flex: none;
  font-size: 0.9375rem;
  white-space: nowrap;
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

.nav .button {
  flex: none;
}

@media (prefers-reduced-motion: no-preference) {
  .nav { view-transition-name: header; }
}

@media (max-width: 40rem) {
  .nav {
    --header-height: 4rem;
    gap: 1.1rem;
    height: 4rem;
  }

  .nav__link--extra {
    display: none;
  }
}

@media (width < 22.5rem) {
  .nav {
    gap: 0.55rem;
  }

  .nav__home {
    gap: 0;
    width: 1.75rem;
    overflow: hidden;
    white-space: nowrap;
  }
}

/* A phone with much larger text. The same button follows below. */
@media (width < 17rem) {
  .nav .button {
    display: none;
  }
}
</style>
