<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useData } from "vitepress";
import type { Header } from "vitepress";

const { page } = useData();
const active = ref("");

function collectHeadings(headers: readonly Header[], out: Header[]): Header[] {
  for (const header of headers) {
    if (header.level === 2) out.push(header);
    collectHeadings(header.children, out);
  }
  return out;
}

const headings = computed(() => collectHeadings(page.value.headers, []));

const THRESHOLD = 128;

function update(): void {
  const list = headings.value;
  const first = list[0];
  const last = list[list.length - 1];
  if (first === undefined || last === undefined) return;
  const root = document.documentElement;
  const scrollable = root.scrollHeight > window.innerHeight + 1;
  const atEnd =
    scrollable &&
    window.scrollY > 0 &&
    window.innerHeight + window.scrollY >= root.scrollHeight - 1;
  if (atEnd) {
    active.value = last.slug;
    return;
  }
  let current = first.slug;
  for (const header of list) {
    const element = document.getElementById(header.slug);
    if (element === null) continue;
    if (element.getBoundingClientRect().top <= THRESHOLD) current = header.slug;
    else break;
  }
  active.value = current;
}

let frame = 0;

function onScroll(): void {
  if (frame !== 0) return;
  frame = window.requestAnimationFrame(() => {
    frame = 0;
    update();
  });
}

function select(slug: string): void {
  active.value = slug;
}

watch(
  () => page.value.relativePath,
  () => {
    active.value = headings.value[0]?.slug ?? "";
    void nextTick(update);
  },
  { flush: "post" },
);

watch(headings, () => {
  active.value = headings.value[0]?.slug ?? "";
  void nextTick(update);
});

onMounted(() => {
  active.value = headings.value[0]?.slug ?? "";
  window.addEventListener("scroll", onScroll, { passive: true });
  window.addEventListener("resize", onScroll);
  update();
});

onBeforeUnmount(() => {
  if (frame !== 0) window.cancelAnimationFrame(frame);
  window.removeEventListener("scroll", onScroll);
  window.removeEventListener("resize", onScroll);
});
</script>

<template>
  <aside v-if="headings.length >= 2" class="here">
    <h2>On this page</h2>
    <ul>
      <li v-for="header in headings" :key="header.slug">
        <a
          :href="header.link"
          :aria-current="header.slug === active ? 'true' : undefined"
          @click="select(header.slug)"
        >
          {{ header.title }}
        </a>
      </li>
    </ul>
  </aside>
</template>

<style scoped>
.here {
  font-size: 0.9063rem;
}

.here h2 {
  font-size: 0.9063rem;
  font-weight: 620;
  color: var(--text-strong);
}

.here ul {
  margin-top: 0.4rem;
}

.here a {
  display: block;
  padding: 0.28rem 0;
  color: var(--text-faint);
  text-decoration: none;
}

.here a:hover {
  color: var(--text-mute);
}

.here a[aria-current] {
  color: var(--text-strong);
}

@media (max-width: 74rem) {
  .here {
    display: none;
  }
}
</style>
