<script setup lang="ts">
import { ref, watch } from "vue";
import { useData, withBase } from "vitepress";
import { LINKS } from "../../pages";
import SiteSidebar from "./SiteSidebar.vue";

defineProps<{ current?: "docs" | "whats-new" }>();

const { page } = useData();
const menu = ref<HTMLElement | null>(null);

function close(): void {
  const element = menu.value;
  if (element?.matches(":popover-open")) element.hidePopover();
}

function onClick(event: MouseEvent): void {
  if (event.target instanceof Element && event.target.closest("a") !== null) close();
}

watch(() => page.value.relativePath, close);
</script>

<template>
  <div id="docs-menu" ref="menu" popover class="menu" @click="onClick">
    <SiteSidebar variant="menu" />
    <nav class="menu__links" aria-label="More">
      <a
        :href="withBase('/whats-new')"
        :aria-current="current === 'whats-new' ? 'page' : undefined"
      >
        What's new
      </a>
      <a :href="LINKS.repository" target="_blank" rel="noreferrer">GitHub</a>
      <a :href="withBase('/#get')">Download</a>
    </nav>
  </div>
</template>

<style scoped>
.menu {
  position: fixed;
  inset: 4.25rem var(--edge) auto auto;
  width: min(calc(100vw - 2 * var(--edge)), 21rem);
  max-height: calc(100dvh - 5rem);
  margin: 0;
  padding: 0.75rem;
  border: 1px solid var(--border-1);
  border-radius: 10px;
  background: var(--bg-1);
  color: var(--text);
  box-shadow: var(--shadow-3);
  overflow-y: auto;
  opacity: 0;
  transition:
    opacity 0.12s var(--settle),
    translate 0.12s var(--settle),
    display 0.12s var(--settle),
    overlay 0.12s var(--settle);
  transition-behavior: allow-discrete;
}

.menu:popover-open {
  opacity: 1;
  transition-duration: 0.16s;
}

@starting-style {
  .menu:popover-open {
    opacity: 0;
  }
}

@media (prefers-reduced-motion: no-preference) {
  .menu { translate: 0 -6px; }
  .menu:popover-open { translate: 0 0; }

  @starting-style {
    .menu:popover-open { translate: 0 -6px; }
  }
}

.menu__links {
  display: grid;
  margin-top: 0.75rem;
  padding-top: 0.75rem;
  border-top: 1px solid var(--border-1);
}

.menu__links a {
  display: block;
  padding: 0.28rem 0.75rem;
  border-radius: 6px;
  font-size: 0.9375rem;
  color: var(--text-mute);
  text-decoration: none;
  transition: color var(--quick) var(--settle);
}

.menu__links a:hover {
  color: var(--text-strong);
}

.menu__links a[aria-current] {
  background: var(--bg-3);
  color: var(--text-strong);
  font-weight: 600;
}

@media (min-width: 56.0625rem) {
  .menu {
    display: none;
  }
}
</style>
