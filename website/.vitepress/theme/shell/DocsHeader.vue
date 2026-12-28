<script setup lang="ts">
import { Menu, Search } from "@lucide/vue";
import { withBase } from "vitepress";
import { LINKS } from "../../pages";
import HomeLink from "./HomeLink.vue";
import PhoneMenu from "./PhoneMenu.vue";
import ThemeSwitch from "./ThemeSwitch.vue";

defineProps<{ current?: "docs" | "whats-new" }>();
const emit = defineEmits<{ search: [] }>();
</script>

<template>
  <header class="top">
    <div class="top__in">
      <HomeLink class="top__home" />
      <button
        class="find needs-js"
        type="button"
        aria-keyshortcuts="/"
        @click="emit('search')"
      >
        <Search class="i" aria-hidden="true" />
        <span>Search<span class="find__what"> the docs</span></span>
        <kbd aria-hidden="true">/</kbd>
      </button>
      <button
        class="pages"
        type="button"
        popovertarget="docs-menu"
        aria-label="All pages"
        aria-controls="docs-menu"
      >
        <Menu class="i" aria-hidden="true" />
      </button>
      <nav class="top__links" aria-label="Site">
        <a
          :href="withBase('/docs/install')"
          :aria-current="current === 'docs' ? 'page' : undefined"
        >
          Docs
        </a>
        <a
          :href="withBase('/whats-new')"
          :aria-current="current === 'whats-new' ? 'page' : undefined"
        >
          What's new
        </a>
        <a class="top__github" :href="LINKS.repository" target="_blank" rel="noreferrer">GitHub</a>
        <ThemeSwitch />
        <a class="button" :href="withBase('/#get')">Download</a>
      </nav>
    </div>
  </header>
  <PhoneMenu :current="current" />
</template>

<style scoped>
.top {
  position: sticky;
  top: 0;
  z-index: 2;
  border-bottom: 1px solid var(--border-1);
  background: color-mix(in oklab, var(--bg-1) 92%, transparent);
  backdrop-filter: blur(10px);
}

/* The line is always there, unless the browser can bring it in while scrolling. */
@media screen and (prefers-reduced-motion: no-preference) {
  @supports (animation-timeline: scroll()) {
    .top {
      border-bottom-color: transparent;
      animation-name: top-line;
      animation-timing-function: linear;
      animation-fill-mode: both;
      animation-timeline: scroll();
      animation-range: 0 48px;
    }
  }
}

@keyframes top-line {
  from { border-bottom-color: transparent; }
  to { border-bottom-color: var(--border-1); }
}

.top__in {
  --header-height: 4.25rem;
  display: grid;
  grid-template-columns: 15rem minmax(0, 1fr) auto;
  gap: 3rem;
  align-items: center;
  width: min(100% - 2 * var(--edge), 78rem);
  height: 4.25rem;
  margin-inline: auto;
}

.find {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  max-width: 26rem;
  height: 2.5rem;
  padding: 0 0.75rem;
  border: 1px solid var(--border-2);
  border-radius: 8px;
  background: var(--bg-2);
  color: var(--text-faint);
  font-family: inherit;
  font-size: 0.9375rem;
  text-align: left;
  cursor: pointer;
  transition:
    background-color var(--quick) var(--settle),
    border-color var(--quick) var(--settle),
    color var(--quick) var(--settle);
}

.find:hover {
  border-color: var(--border-3);
  color: var(--text-mute);
}

.find kbd {
  margin-left: auto;
}

.pages {
  display: none;
  place-items: center;
  width: 2.5rem;
  height: 2.5rem;
  border: 1px solid var(--border-2);
  border-radius: 8px;
  background: var(--bg-2);
  color: var(--text-strong);
  font-family: inherit;
  font-size: 1.15rem;
  cursor: pointer;
  transition:
    background-color var(--quick) var(--settle),
    border-color var(--quick) var(--settle),
    color var(--quick) var(--settle);
}

.pages:hover {
  border-color: var(--border-3);
}

.top__links {
  display: flex;
  align-items: center;
  gap: 1.6rem;
  font-size: 0.9375rem;
}

.top__links a {
  color: var(--text-mute);
  text-decoration: none;
}

.top__links a:not(.button) {
  transition: color var(--quick) var(--settle);
}

.top__links a:hover {
  color: var(--text-strong);
}

.top__links a[aria-current] {
  color: var(--text-strong);
  font-weight: 600;
}

.top__links a.button {
  padding: 0.5rem 0.95rem;
  border-radius: 8px;
  background: var(--text-strong);
  color: var(--bg-1);
  font-size: 0.9375rem;
  font-weight: 600;
  line-height: 1.55;
}

.top__links a.button:hover {
  background: var(--text);
  color: var(--bg-1);
}

@media (max-width: 56rem) {
  .top__in {
    --header-height: 3.75rem;
    grid-template-columns: auto minmax(0, 1fr) auto;
    gap: 0.75rem;
    height: 3.75rem;
  }

  .pages {
    display: grid;
  }

  .top__links {
    display: none;
  }

  .find {
    justify-self: end;
    width: 100%;
    max-width: 14rem;
  }

  .find kbd {
    display: none;
  }
}

@media (min-width: 56.0625rem) and (max-width: 68.75rem) {
  .top__links {
    gap: 1rem;
  }

  .top__github {
    display: none;
  }
}

@media (max-width: 23.5rem) {
  .find__what {
    display: none;
  }
}

/* A phone with larger text: first the name of PRism makes room, then the word for the search. */
@media (width < 20rem) {
  .top__home {
    gap: 0;
    width: 1.75rem;
    overflow: hidden;
    white-space: nowrap;
  }
}

@media (width < 15rem) {
  .top__in {
    gap: 0.375rem;
  }

  .find {
    justify-content: center;
    width: 2.5rem;
    padding: 0;
  }

  .find > span {
    position: absolute;
    width: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
}

@media (prefers-reduced-motion: no-preference) {
  .top { view-transition-name: header; }
}
</style>
