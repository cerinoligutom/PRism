<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef, watch } from "vue";
import { useData, type Header } from "vitepress";
import { textScale } from "@/lib/rem";
import { useMarker } from "./useMarker";

/** How far below the top of the window a heading counts as reached, at the default text size. The header covers 69 px of it. */
const REACHED = 128;

const { page } = useData();
const active = ref("");

function sections(headers: readonly Header[]): Header[] {
  return headers.flatMap((header) => (header.level === 2 ? [header] : sections(header.children)));
}

const headings = computed(() => sections(page.value.headers));

const track = useTemplateRef<HTMLElement>("track");
const marker = useTemplateRef<HTMLElement>("marker");
const markerReady = useMarker({
  root: track,
  field: marker,
  trigger: () => [headings.value, active.value],
});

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
  const limit = REACHED * textScale();
  const reached = headings.value.filter(({ slug }) => {
    const top = document.getElementById(slug)?.getBoundingClientRect().top;
    return top !== undefined && top <= limit;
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
  <nav
    v-if="headings.length >= 2"
    class="here"
    :class="{ 'here--ready': markerReady }"
    aria-labelledby="here-title"
  >
    <h2 id="here-title" class="here__title">On this page</h2>
    <div ref="track" class="here__track">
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
      <span ref="marker" class="here__marker" aria-hidden="true"></span>
    </div>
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

.here__track {
  position: relative;
  margin-top: 0.4rem;
}

.here__track::before {
  content: "";
  position: absolute;
  top: 0;
  bottom: 0;
  left: 0;
  width: 1px;
  background: var(--border-1);
}

.here__marker {
  position: absolute;
  top: 0;
  left: 0;
  width: 2px;
  border-radius: 1px;
  background: var(--text-strong);
  pointer-events: none;
  opacity: 0;
}

.here--ready .here__marker {
  opacity: 1;
}

.here__link {
  display: block;
  padding: 0.28rem 0 0.28rem 0.9rem;
  color: var(--text-faint);
  text-decoration: none;
  transition: color var(--quick) var(--settle);
}

.here__link:hover {
  color: var(--text-mute);
}

.here__link[aria-current] {
  color: var(--text-strong);
}

@media (prefers-reduced-motion: no-preference) {
  .here--ready .here__marker {
    transition:
      transform var(--calm) var(--settle),
      height var(--calm) var(--settle);
  }
}
</style>
