<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useData, type Header } from "vitepress";

/** How far below the top of the window a heading counts as reached. The header covers 69 px of it. */
const REACHED = 128;

const { page } = useData();
const active = ref("");

function sections(headers: readonly Header[]): Header[] {
  return headers.flatMap((header) => (header.level === 2 ? [header] : sections(header.children)));
}

const headings = computed(() => sections(page.value.headers));

/** The heading clicked last, until the page has been there. */
let clicked = "";
let atEnd = false;

function update(): void {
  const root = document.documentElement;
  const wasAtEnd = atEnd;
  atEnd = window.scrollY > 0 && window.innerHeight + window.scrollY >= root.scrollHeight - 1;
  // The last headings can't reach the top, so the end of the page is theirs.
  if (atEnd) {
    active.value = clicked || (headings.value.at(-1)?.slug ?? "");
    return;
  }
  const reached = headings.value.filter(({ slug }) => {
    const top = document.getElementById(slug)?.getBoundingClientRect().top;
    return top !== undefined && top <= REACHED;
  });
  active.value = (reached.at(-1) ?? headings.value[0])?.slug ?? "";
  if (wasAtEnd || active.value === clicked) clicked = "";
}

function select(slug: string): void {
  clicked = slug;
  active.value = slug;
}

let frame = 0;

function onScroll(): void {
  if (frame !== 0) return;
  frame = window.requestAnimationFrame(() => {
    frame = 0;
    update();
  });
}

watch(
  headings,
  () => {
    clicked = "";
    update();
  },
  { flush: "post" },
);

onMounted(() => {
  window.addEventListener("scroll", onScroll, { passive: true });
  window.addEventListener("resize", onScroll);
  update();
});

onBeforeUnmount(() => {
  window.cancelAnimationFrame(frame);
  window.removeEventListener("scroll", onScroll);
  window.removeEventListener("resize", onScroll);
});
</script>

<template>
  <nav v-if="headings.length >= 2" class="here" aria-labelledby="here-title">
    <h2 id="here-title" class="here__title">On this page</h2>
    <ul class="here__list">
      <li v-for="heading in headings" :key="heading.slug">
        <a
          class="here__link"
          :href="heading.link"
          :aria-current="heading.slug === active ? 'true' : undefined"
          @click="select(heading.slug)"
          >{{ heading.title }}</a
        >
      </li>
    </ul>
  </nav>
</template>

<style scoped>
.here {
  position: sticky;
  top: calc(4.25rem + 1.5rem);
  align-self: start;
  max-height: calc(100dvh - 4.25rem - 3rem);
  overflow-y: auto;
  font-size: 0.9063rem;
}

.here__title {
  font-size: inherit;
  font-weight: 620;
}

.here__list {
  margin-top: 0.4rem;
}

.here__link {
  display: block;
  padding: 0.28rem 0;
  color: var(--text-faint);
  text-decoration: none;
}

.here__link:hover {
  color: var(--text-mute);
}

.here__link[aria-current] {
  color: var(--text-strong);
}
</style>
