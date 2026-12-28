<script setup lang="ts">
import { computed } from "vue";
import { useData, withBase } from "vitepress";
import { neighbours } from "./docs";

const { page } = useData();
const links = computed(() => neighbours(page.value.relativePath));
</script>

<template>
  <nav
    v-if="links.before !== undefined || links.next !== undefined"
    class="doc__next"
    aria-label="More pages"
  >
    <a
      v-if="links.before !== undefined"
      class="doc__next-link"
      :href="withBase(links.before.path)"
    >
      <span>Before</span>
      {{ links.before.title }}
    </a>
    <a
      v-if="links.next !== undefined"
      class="doc__next-link doc__next-link--next"
      :href="withBase(links.next.path)"
    >
      <span>Next</span>
      {{ links.next.title }}
    </a>
  </nav>
</template>

<style scoped>
.doc__next {
  display: flex;
  justify-content: space-between;
  gap: 1rem;
  margin-top: 4rem;
  padding-top: 1.5rem;
  border-top: 1px solid var(--border-1);
}

.doc__next-link {
  font-size: 1.0625rem;
  font-weight: 600;
  color: var(--text-strong);
  text-decoration: none;
  transition: color var(--quick) var(--settle);
}

.doc__next-link--next {
  margin-left: auto;
  text-align: right;
}

.doc__next-link span {
  display: block;
  font-size: 0.875rem;
  font-weight: 400;
  color: var(--text-faint);
  transition: color var(--quick) var(--settle);
}

.doc__next-link:hover span {
  color: var(--text-mute);
}

@media (width < 20rem) {
  .doc__next {
    flex-direction: column;
  }
}

@media (hover: hover) and (prefers-reduced-motion: no-preference) {
  .doc__next-link {
    transition:
      color var(--quick) var(--settle),
      translate var(--quick) var(--settle);
  }

  .doc__next-link:hover {
    translate: -3px 0;
  }

  .doc__next-link--next:hover {
    translate: 3px 0;
  }
}
</style>
