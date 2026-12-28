<script setup lang="ts">
import { computed, useTemplateRef } from "vue";
import { useData, withBase } from "vitepress";
import { DOCS } from "../../pages";
import { useMarker } from "./useMarker";

const props = withDefaults(defineProps<{ variant?: "page" | "menu" }>(), {
  variant: "page",
});

const { page } = useData();
const current = computed(() => `/${page.value.relativePath.replace(/\.md$/, "")}`);

const nav = useTemplateRef<HTMLElement>("nav");
const field = useTemplateRef<HTMLElement>("field");
const ready = useMarker({
  root: nav,
  field,
  trigger: () => current.value,
});

function isCurrent(path: string): boolean {
  return current.value === path;
}
</script>

<template>
  <nav
    ref="nav"
    class="side"
    :class="[`side--${props.variant}`, { 'side--ready': ready }]"
    aria-label="Docs"
  >
    <span ref="field" class="side__field" aria-hidden="true"></span>
    <template v-for="group in DOCS" :key="group.title">
      <h2>{{ group.title }}</h2>
      <ul>
        <li v-for="doc in group.pages" :key="doc.path">
          <a
            :href="withBase(doc.path)"
            :aria-current="isCurrent(doc.path) ? 'page' : undefined"
          >
            {{ doc.title }}
          </a>
        </li>
      </ul>
    </template>
  </nav>
</template>

<style scoped>
.side {
  position: relative;
  font-size: 0.9688rem;
  color: var(--text);
}

.side__field {
  position: absolute;
  top: 0;
  inset-inline: 0;
  z-index: 0;
  border-radius: 6px;
  background: var(--bg-3);
  pointer-events: none;
  opacity: 0;
}

.side--ready .side__field {
  opacity: 1;
}

.side--page {
  position: sticky;
  top: calc(4.25rem + 1.5rem);
  align-self: start;
  max-height: calc(100dvh - 4.25rem - 3rem);
  overflow-y: auto;
}

.side h2 {
  margin-top: 2rem;
  padding-left: 0.75rem;
  font-size: 0.9375rem;
  font-weight: 620;
  color: var(--text-strong);
}

.side h2:first-of-type {
  margin-top: 0;
}

.side ul {
  margin-top: 0.4rem;
}

.side li a {
  position: relative;
  z-index: 1;
  display: block;
  padding: 0.28rem 0.75rem;
  border-radius: 6px;
  color: var(--text-mute);
  text-decoration: none;
  transition: color var(--quick) var(--settle);
}

.side li a:hover {
  color: var(--text-strong);
}

.side li a[aria-current] {
  background: var(--bg-3);
  color: var(--text-strong);
  font-weight: 600;
}

/* The field takes over from the link once it has been positioned. */
.side--ready li a[aria-current] {
  background: transparent;
}

@media (prefers-reduced-motion: no-preference) {
  .side--ready .side__field {
    transition:
      transform var(--calm) var(--settle),
      height var(--calm) var(--settle);
  }
}

/* The sidebar stays live through a page change, so its marker glides. */
@media (min-width: 56.0625rem) and (prefers-reduced-motion: no-preference) {
  .side--page { view-transition-name: side; }
}
</style>
