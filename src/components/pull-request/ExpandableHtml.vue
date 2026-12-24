<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";

import PRismMarkdown from "@/components/ui/PRismMarkdown.vue";

const props = withDefaults(
  defineProps<{
    html: string | null;
    url?: string | null;
    fallback?: string | null;
    /** Cut tall content at `limit` pixels until "Show all" is clicked. */
    clamp?: boolean;
    limit?: number;
  }>(),
  {
    url: null,
    fallback: null,
    clamp: true,
    limit: 320,
  },
);

const expanded = ref(false);
const isTall = ref(false);
const contentEl = ref<HTMLElement | null>(null);
let observer: ResizeObserver | null = null;

function measure(): void {
  if (!props.clamp || expanded.value) return;
  const el = contentEl.value;
  if (el === null) return;
  isTall.value = el.scrollHeight > props.limit;
}

function measureSoon(): void {
  void nextTick(measure);
}

watch(
  () => [props.html, props.fallback, props.url, props.clamp],
  () => {
    isTall.value = false;
    measureSoon();
  },
);

onMounted(() => {
  measureSoon();
  if (typeof ResizeObserver !== "undefined" && contentEl.value !== null) {
    observer = new ResizeObserver(() => measure());
    observer.observe(contentEl.value);
  }
});

watch(contentEl, (el, previous) => {
  if (observer === null) return;
  if (previous !== null) observer.unobserve(previous);
  if (el !== null) observer.observe(el);
  measureSoon();
});

onBeforeUnmount(() => {
  observer?.disconnect();
  observer = null;
});
</script>

<template>
  <div class="expandable">
    <div
      ref="contentEl"
      class="expandable__content"
      :class="{ 'expandable__content--clamped': clamp && isTall && !expanded }"
    >
      <PRismMarkdown :html="html" :fallback="fallback" :url="url" />
    </div>
    <button
      v-if="clamp && isTall && !expanded"
      type="button"
      class="expandable__show"
      aria-expanded="false"
      @click="expanded = true"
    >
      Show all
    </button>
  </div>
</template>

<style scoped>
.expandable {
  min-width: 0;
  max-width: 100%;
}

.expandable__content {
  min-width: 0;
  max-width: 100%;
}

.expandable__content--clamped {
  max-height: 320px;
  overflow: hidden;
}

.expandable__show {
  margin-top: 4px;
  padding: 0;
  border: 0;
  background: none;
  color: var(--accent-strong);
  font: 500 var(--fs-11) var(--font-sans);
  cursor: pointer;
}

.expandable__show:hover {
  text-decoration: underline;
}
</style>
