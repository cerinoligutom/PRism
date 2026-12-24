<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";

import type { Row } from "@/api/types";
import PullRequestPane from "@/components/pull-request/PullRequestPane.vue";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { keyText, sameKey } from "@/lib/keys";
import { useInboxStore } from "@/stores/inbox";

const props = withDefaults(
  defineProps<{
    /** Rows from the page, so a pane for an archived or listed row has a title at once. */
    rows?: readonly Row[];
  }>(),
  { rows: undefined },
);

const MIN_LIST = 380;
const MIN_PANE = 440;
const DEFAULT_RATIO = 5 / 11;
const STEP = 16;
const STORAGE_KEY = "prism:pane-split";

const inbox = useInboxStore();
const { current } = useOpenPullRequest();

/** What the list knows already, so the pane has a title at once. */
const row = computed<Row | null>(() => {
  const open = current.value;
  if (open === null) return null;
  if (props.rows !== undefined) {
    const fromPage = props.rows.find((item) => sameKey(item.key, open.key));
    if (fromPage !== undefined) return fromPage;
  }
  return inbox.rows.find((item) => sameKey(item.key, open.key)) ?? null;
});

const pageEl = ref<HTMLElement | null>(null);
const containerWidth = ref(0);
const ratio = ref(readRatio());
const dragging = ref(false);

function readRatio(): number {
  if (typeof window === "undefined") return DEFAULT_RATIO;
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw === null) return DEFAULT_RATIO;
    const value = Number(raw);
    if (!Number.isFinite(value)) return DEFAULT_RATIO;
    return Math.min(0.85, Math.max(0.15, value));
  } catch {
    return DEFAULT_RATIO;
  }
}

function writeRatio(value: number): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(STORAGE_KEY, String(value));
  } catch {
    // Storage may be disabled; the divider still works for this session.
  }
}

const maxLeft = computed(() => {
  if (containerWidth.value <= 0) return MIN_LIST;
  return Math.max(MIN_LIST, containerWidth.value - MIN_PANE);
});

const leftWidth = computed<number | null>(() => {
  const width = containerWidth.value;
  if (width <= 0) return null;
  const raw = Math.round(width * ratio.value);
  return Math.min(maxLeft.value, Math.max(MIN_LIST, raw));
});

const splitStyle = computed<string>(() => {
  if (leftWidth.value === null) return "";
  return `--split-left: ${leftWidth.value}px`;
});

function updateFromLeft(nextLeft: number): void {
  if (containerWidth.value <= 0) return;
  const clamped = Math.min(maxLeft.value, Math.max(MIN_LIST, nextLeft));
  ratio.value = clamped / containerWidth.value;
  writeRatio(ratio.value);
}

function measure(): void {
  const el = pageEl.value;
  if (el === null) return;
  const rect = el.getBoundingClientRect();
  const width = rect.width > 0 ? rect.width : el.clientWidth ||
    (typeof window === "undefined" ? 0 : window.innerWidth);
  containerWidth.value = width;
}

let observer: ResizeObserver | null = null;

function onWindowResize(): void {
  measure();
}

onMounted(() => {
  measure();
  if (typeof ResizeObserver !== "undefined" && pageEl.value !== null) {
    observer = new ResizeObserver(() => measure());
    observer.observe(pageEl.value);
  } else if (typeof window !== "undefined") {
    window.addEventListener("resize", onWindowResize);
  }
});

onBeforeUnmount(() => {
  observer?.disconnect();
  observer = null;
  if (typeof window !== "undefined") {
    window.removeEventListener("resize", onWindowResize);
    stopDrag();
  }
});

function onKeydown(event: KeyboardEvent): void {
  if (leftWidth.value === null) return;
  if (event.key === "ArrowLeft") {
    event.preventDefault();
    updateFromLeft(leftWidth.value - STEP);
  } else if (event.key === "ArrowRight") {
    event.preventDefault();
    updateFromLeft(leftWidth.value + STEP);
  } else if (event.key === "Home") {
    event.preventDefault();
    updateFromLeft(MIN_LIST);
  } else if (event.key === "End") {
    event.preventDefault();
    updateFromLeft(maxLeft.value);
  }
}

function onPointerMove(event: PointerEvent): void {
  if (!dragging.value || pageEl.value === null) return;
  const rect = pageEl.value.getBoundingClientRect();
  updateFromLeft(event.clientX - rect.left);
}

function stopDrag(): void {
  if (!dragging.value) return;
  dragging.value = false;
  if (typeof window !== "undefined") {
    window.removeEventListener("pointermove", onPointerMove);
    window.removeEventListener("pointerup", stopDrag);
    window.removeEventListener("pointercancel", stopDrag);
    document.body.style.cursor = "";
    document.body.style.userSelect = "";
  }
}

function onPointerDown(event: PointerEvent): void {
  if (event.button !== 0) return;
  event.preventDefault();
  dragging.value = true;
  if (typeof window !== "undefined") {
    window.addEventListener("pointermove", onPointerMove);
    window.addEventListener("pointerup", stopDrag);
    window.addEventListener("pointercancel", stopDrag);
    document.body.style.cursor = "col-resize";
    document.body.style.userSelect = "none";
  }
}
</script>

<template>
  <div
    ref="pageEl"
    class="page"
    :class="{
      'page--split': current !== null,
      'page--sized': current !== null && leftWidth !== null,
      'page--dragging': dragging,
    }"
    :style="current !== null ? splitStyle : ''"
  >
    <slot />
    <template v-if="current !== null">
      <PullRequestPane
        :key="keyText(current.key)"
        :pull-request="current.key"
        :ask="current.ask"
        :row="row"
      />
      <div
        class="page__divider"
        role="separator"
        aria-orientation="vertical"
        aria-label="Resize the pull request"
        aria-valuemin="380"
        :aria-valuemax="maxLeft"
        :aria-valuenow="leftWidth ?? 0"
        tabindex="0"
        @keydown="onKeydown"
        @pointerdown="onPointerDown"
      />
    </template>
  </div>
</template>

<style scoped>
.page {
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  min-height: 0;
  min-width: 0;
}

.page--split {
  grid-template-columns: minmax(380px, 5fr) minmax(440px, 6fr);
}

.page--split.page--sized {
  grid-template-columns: var(--split-left, minmax(380px, 5fr)) minmax(0, 1fr);
}

.page--dragging {
  user-select: none;
}

.page__divider {
  position: absolute;
  top: 0;
  bottom: 0;
  left: var(--split-left, 45%);
  width: 10px;
  margin-left: -5px;
  cursor: col-resize;
  z-index: 4;
  touch-action: none;
}

.page__divider::after {
  content: "";
  position: absolute;
  top: 0;
  bottom: 0;
  left: 50%;
  width: 2px;
  margin-left: -1px;
  background: transparent;
  transition: background 0.12s;
}

.page__divider:hover::after,
.page__divider:focus-visible::after,
.page--dragging .page__divider::after {
  background: var(--accent);
}

.page__divider:focus-visible {
  outline: none;
}

@media (max-width: 1159px) {
  .page--split,
  .page--split.page--sized {
    grid-template-columns: minmax(0, 1fr);
    position: relative;
  }

  .page--split :slotted(*) {
    visibility: hidden;
  }

  .page--split :deep(.detail) {
    position: absolute;
    inset: 0;
    width: 100%;
    z-index: 5;
  }

  .page__divider {
    display: none;
  }
}

@media (prefers-reduced-motion: reduce) {
  .page__divider::after {
    transition: none;
  }
}
</style>
