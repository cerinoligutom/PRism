<script setup lang="ts">
import { computed } from "vue";
import { useData, withBase } from "vitepress";
import { DOCS } from "../../pages";

const props = withDefaults(defineProps<{ variant?: "page" | "menu" }>(), {
  variant: "page",
});

const { page } = useData();
const current = computed(() => `/${page.value.relativePath.replace(/\.md$/, "")}`);

function isCurrent(path: string): boolean {
  return current.value === path;
}
</script>

<template>
  <nav class="side" :class="`side--${props.variant}`" aria-label="Docs">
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
  font-size: 0.9688rem;
  color: var(--text);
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

.side h2:first-child {
  margin-top: 0;
}

.side ul {
  margin-top: 0.4rem;
}

.side li a {
  display: block;
  padding: 0.28rem 0.75rem;
  border-radius: 6px;
  color: var(--text-mute);
  text-decoration: none;
}

.side li a:hover {
  color: var(--text-strong);
}

.side li a[aria-current] {
  background: var(--bg-3);
  color: var(--text-strong);
  font-weight: 600;
}

@media (max-width: 56rem) {
  .side--page {
    display: none;
  }
}
</style>
