<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";

import InboxRow from "@/components/inbox/InboxRow.vue";
import GuideText from "@/components/guide/GuideText.vue";
import { useNowSeconds } from "@/composables/useNowSeconds";
import {
  GUIDE_PART_ORDER,
  GUIDE_PARTS,
  type GuidePartId,
} from "@/lib/guide";
import {
  guidePartLayout,
  type GuideLine,
  type GuideNumber,
  type GuideOutline,
  type GuidePartBoxes,
  type GuidePartLayout,
  type GuidePartRect,
} from "@/lib/guideParts";
import { sampleRow } from "@/lib/guideSample";
import { pullRequestName } from "@/lib/names";
import { rem, textScale } from "@/lib/rem";
import { plainTitle } from "@/lib/title";
import {
  approvalsCount,
  checksCount,
  standing,
  STATE_INFO,
  stateKind,
  threadsCount,
} from "@/lib/signals";
import { useAppearanceStore } from "@/stores/appearance";

interface PartSpec {
  readonly id: GuidePartId;
  readonly selectors: readonly string[];
}

const PART_SPECS: readonly PartSpec[] = [
  { id: "new", selectors: [".row__dot"] },
  { id: "state", selectors: [".row__state"] },
  {
    id: "title",
    selectors: [".row__title-link", ".row__labels > :not(.row__labels__guard)"],
  },
  { id: "threads", selectors: [".threads"] },
  { id: "reviewers", selectors: [".faces"] },
  { id: "checks", selectors: [".checks"] },
  { id: "standing", selectors: [".row__standing"] },
  {
    id: "about",
    selectors: [
      ".row__meta__repo",
      ".row__meta__author",
      ".row__meta__opened",
      ".row__meta__size",
    ],
  },
  { id: "asks", selectors: [".row__asks"] },
];

const appearance = useAppearanceStore();
const now = useNowSeconds();
const row = computed(() => sampleRow(now.value));
const compact = computed(() => appearance.density === "compact");

const stageEl = ref<HTMLElement | null>(null);
const cardEl = ref<HTMLElement | null>(null);
const layout = ref<GuidePartLayout | null>(null);
const hovered = ref<GuidePartId | null>(null);

const stageLabel = computed(() => {
  const value = row.value;
  const threads = threadsCount(value.threads);
  const reviews = approvalsCount(value.reviewers);
  const checks = checksCount(value.checks);
  return [
    `Sample pull request ${pullRequestName(value)}: ${plainTitle(value.title)}.`,
    `State: ${STATE_INFO[stateKind(value)].word}.`,
    `Label: ${standing(value, now.value).word}.`,
    threads === null
      ? "No threads."
      : `Threads: ${threads.done} of ${threads.total} resolved.`,
    reviews === null
      ? "No reviewers."
      : `Reviewers: ${reviews.done} of ${reviews.total} approved.`,
    checks === null ? "No checks." : `Checks: ${checks.done} of ${checks.total} passed.`,
    `${value.asks.length} things need you.`,
  ].join(" ");
});

function partNumber(id: GuidePartId): number {
  return GUIDE_PART_ORDER.indexOf(id) + 1;
}

function rectBox(el: Element, origin: DOMRect, scale: number): GuidePartRect {
  const rect = el.getBoundingClientRect();
  return {
    left: (rect.left - origin.left) / scale,
    top: (rect.top - origin.top) / scale,
    width: rect.width / scale,
    height: rect.height / scale,
  };
}

function displayBox(root: HTMLElement, selector: string): DOMRect | null {
  const el = root.querySelector<HTMLElement>(selector);
  if (el === null) return null;
  const style = getComputedStyle(el);
  if (style.display === "none" || style.visibility === "hidden") return null;
  const rect = el.getBoundingClientRect();
  return rect.width > 0 && rect.height > 0 ? rect : null;
}

function firstLineBox(root: HTMLElement, selectors: readonly string[]): DOMRect | null {
  for (const selector of selectors) {
    const box = displayBox(root, selector);
    if (box !== null) return box;
  }
  return null;
}

function lineSelectors(id: GuidePartId, selector: string): readonly string[] {
  switch (id) {
    case "title":
      return selector === ".row__title-link"
        ? [".row__title", ".row__main"]
        : [".row__labels", ".row__title", ".row__main"];
    case "standing":
      return [".row__meta", ".row__main"];
    case "about":
      return [".row__meta__parts", ".row__meta", ".row__main"];
    case "threads":
    case "reviewers":
    case "checks":
      return [".row__signals"];
    case "asks":
      return [".row__asks", ".row"];
    default:
      return [".row"];
  }
}

/**
 * WebKit rounds the height of a line of text to whole pixels, so at the larger text sizes
 * a part that wrapped out of sight can still touch its line by a fraction of one.
 */
const TOUCHING = 1;

function intersects(a: DOMRect, b: DOMRect): boolean {
  return (
    Math.min(a.right, b.right) - Math.max(a.left, b.left) > TOUCHING &&
    Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > TOUCHING
  );
}

function isEmptyElement(el: HTMLElement): boolean {
  if (el.matches(".threads--empty, .faces--empty, .checks--empty")) return true;
  if (el.matches(".row__dot")) return false;
  if (el.childElementCount > 0) return false;
  return (el.textContent ?? "").trim() === "";
}

function isVisiblePart(el: HTMLElement, line: DOMRect | null): boolean {
  const style = getComputedStyle(el);
  if (style.display === "none" || style.visibility === "hidden") return false;
  const rect = el.getBoundingClientRect();
  if (rect.width <= 0 || rect.height <= 0) return false;
  if (isEmptyElement(el)) return false;
  return line === null || intersects(rect, line);
}

function unionRects(rects: readonly GuidePartRect[]): GuidePartRect | null {
  const first = rects[0];
  if (first === undefined) return null;
  let left = first.left;
  let top = first.top;
  let right = first.left + first.width;
  let bottom = first.top + first.height;
  for (const rect of rects.slice(1)) {
    left = Math.min(left, rect.left);
    top = Math.min(top, rect.top);
    right = Math.max(right, rect.left + rect.width);
    bottom = Math.max(bottom, rect.top + rect.height);
  }
  return { left, top, width: right - left, height: bottom - top };
}

function collectBoxes(stage: HTMLElement, root: HTMLElement): GuidePartBoxes {
  const origin = stage.getBoundingClientRect();
  const scale = textScale();
  const boxes: GuidePartBoxes = {};
  for (const spec of PART_SPECS) {
    const rects: GuidePartRect[] = [];
    for (const selector of spec.selectors) {
      const line = firstLineBox(root, lineSelectors(spec.id, selector));
      for (const el of root.querySelectorAll<HTMLElement>(selector)) {
        if (!isVisiblePart(el, line)) continue;
        rects.push(rectBox(el, origin, scale));
      }
    }
    const box = unionRects(rects);
    if (box !== null) boxes[spec.id] = box;
  }
  return boxes;
}

let observer: ResizeObserver | null = null;
const observed = new WeakSet<Element>();
let disposed = false;

function observeElement(el: Element | null): void {
  if (el === null || observer === null || observed.has(el)) return;
  observed.add(el);
  observer.observe(el);
}

function observeParts(stage: HTMLElement): void {
  observeElement(stage);
  observeElement(cardEl.value);
  for (const spec of PART_SPECS) {
    for (const selector of spec.selectors) {
      for (const el of stage.querySelectorAll(selector)) observeElement(el);
    }
  }
}

function measure(): void {
  const stage = stageEl.value;
  const card = cardEl.value;
  if (stage === null || card === null) return;
  const root = card.querySelector<HTMLElement>(".row");
  if (root === null) return;
  layout.value = guidePartLayout(collectBoxes(stage, root), compact.value);
  observeParts(stage);
}

function clearHover(id: GuidePartId): void {
  if (hovered.value === id) hovered.value = null;
}

function numberStyle(number: GuideNumber): Record<string, string> {
  return { left: rem(number.left), top: rem(number.top) };
}

function lineStyle(line: GuideLine | GuideOutline): Record<string, string> {
  return {
    left: rem(line.left),
    top: rem(line.top),
    width: rem(line.width),
    height: rem(line.height),
  };
}

watch(compact, () => {
  void nextTick().then(() => {
    if (!disposed) measure();
  });
});

onMounted(() => {
  if (typeof ResizeObserver !== "undefined") {
    observer = new ResizeObserver(() => measure());
  }
  window.addEventListener("resize", measure);
  measure();
  const ready = document.fonts?.ready;
  if (ready !== undefined) {
    void ready.then(() => {
      if (!disposed) measure();
    });
  }
});

onBeforeUnmount(() => {
  disposed = true;
  observer?.disconnect();
  observer = null;
  window.removeEventListener("resize", measure);
});
</script>

<template>
  <div class="guide-row">
    <div ref="stageEl" class="parts" role="img" :aria-label="stageLabel">
      <div ref="cardEl" class="parts__row" inert>
        <InboxRow
          :row="row"
          :now="now"
          :open="false"
          :compact="compact"
        />
      </div>
      <template v-if="layout !== null">
        <i
          v-for="line in layout.lines"
          :key="`line-${line.id}`"
          class="parts__line"
          :data-guide-part="line.id"
          :style="lineStyle(line)"
          aria-hidden="true"
        />
        <i
          v-for="number in layout.numbers"
          :key="`number-${number.id}`"
          class="number parts__number"
          :data-guide-part="number.id"
          :style="numberStyle(number)"
          aria-hidden="true"
          @mouseenter="hovered = number.id"
          @mouseleave="clearHover(number.id)"
        >{{ partNumber(number.id) }}</i>
        <div
          v-for="outline in layout.outlines"
          :key="`outline-${outline.id}`"
          class="parts__box"
          :data-guide-part="outline.id"
          :class="{ 'parts__box--on': hovered === outline.id }"
          :style="lineStyle(outline)"
          aria-hidden="true"
          @mouseenter="hovered = outline.id"
          @mouseleave="clearHover(outline.id)"
        />
      </template>
    </div>
    <ol class="parts__list">
      <li
        v-for="(id, index) in GUIDE_PART_ORDER"
        :key="id"
        class="parts__item"
        :class="{ on: hovered === id }"
        @mouseenter="hovered = id"
        @mouseleave="clearHover(id)"
      >
        <span class="number parts__number-inline">{{ index + 1 }}</span>
        <span class="parts__text">
          <b>{{ GUIDE_PARTS[id].name }}</b>
          <GuideText :text="GUIDE_PARTS[id].text" />
        </span>
      </li>
    </ol>
  </div>
</template>

<style scoped>
.guide-row {
  position: relative;
}

.parts {
  position: relative;
  padding: 34px 0 0 34px;
}

.parts__row {
  border: 1px solid var(--border-2);
  border-radius: var(--r-3);
  overflow: hidden;
  container: list / inline-size;
  pointer-events: none;
}

.parts__row :deep(.row) {
  border-bottom: 0;
}

/* Leaves room for the number after the last part of this line. */
.parts__row :deep(.row__meta) {
  padding-right: 26px;
}

/* The signals are below the title here, and their lines come down beside it.
 * So the title and its labels end before the first one, in the middle of the threads. */
@container list (width < 780px) {
  .parts__row :deep(.row__title) {
    padding-right: calc(
      var(--slot-threads) / 2 + var(--slot-reviewers) + var(--slot-checks) + 2 * var(--slot-gap) + 4px
    );
  }
}

.number {
  display: inline-grid;
  place-items: center;
  flex: none;
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: var(--text-strong);
  color: var(--bg-1);
  font-size: var(--fs-10);
  font-weight: 700;
  font-style: normal;
  line-height: 1;
  font-variant-numeric: tabular-nums;
}

.parts__number {
  position: absolute;
  z-index: 2;
}

.parts__line {
  position: absolute;
  z-index: 1;
  background: var(--text-faint);
}

.parts__box {
  position: absolute;
  z-index: 4;
  box-sizing: border-box;
  border: 1.5px solid transparent;
  border-radius: 5px;
  pointer-events: auto;
}

.parts__box--on {
  border-color: var(--accent);
  background: color-mix(in oklab, var(--accent) 10%, transparent);
}

.parts__list {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 4px 20px;
  margin: 14px 0 0 34px;
  padding: 0;
  list-style: none;
}

.parts__item {
  display: flex;
  gap: 10px;
  margin: 0 -8px;
  padding: 7px 8px;
  border-radius: var(--r-3);
  font-size: var(--fs-12);
  line-height: 1.45;
  color: var(--text-mute);
}

.parts__item.on {
  background: var(--bg-3);
}

.parts__number-inline {
  margin-top: 1px;
}

.parts__text {
  min-width: 0;
}

.parts__text b {
  display: block;
  color: var(--text-strong);
  font-weight: 600;
}

@media (prefers-reduced-motion: reduce) {
  .parts__box--on {
    transition: none;
  }
}

@container guide (width >= 560px) {
  .parts__list {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@container guide (width >= 860px) {
  .parts__list {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
}
</style>
