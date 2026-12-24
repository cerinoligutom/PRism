<script setup lang="ts">
import { computed, ref } from "vue";
import { Check, ChevronDown, ChevronRight, LoaderCircle, X } from "@lucide/vue";

import type { CheckRun } from "@/api/types";
import { groupChecks, type CheckView } from "@/lib/pullRequestAsks";
import { openExternal } from "./openExternal";

const props = defineProps<{
  checks: readonly CheckRun[];
  now: number;
}>();

const passedOpen = ref(false);
const groups = computed(() => groupChecks(props.checks, props.now));

function rowKey(view: CheckView, index: number): string {
  return `${view.label}-${view.check.outcome}-${index}`;
}

function openCheck(check: CheckRun): void {
  openExternal(check.url);
}
</script>

<template>
  <section id="checks" data-jump-section="checks" class="block" aria-labelledby="checks-title">
    <h3 id="checks-title" class="block__head">Checks</h3>

    <button
      v-for="(view, index) in groups.failed"
      :key="rowKey(view, index)"
      type="button"
      class="check"
      :disabled="view.check.url === null"
      @click="openCheck(view.check)"
    >
      <X class="icon icon--sm c-changes" aria-hidden="true" />
      <span class="check__label">{{ view.label }}</span>
      <time v-if="view.duration !== null">{{ view.duration }}</time>
    </button>

    <button
      v-for="(view, index) in groups.running"
      :key="rowKey(view, index + 1000)"
      type="button"
      class="check"
      :disabled="view.check.url === null"
      @click="openCheck(view.check)"
    >
      <LoaderCircle class="icon icon--sm c-queued" aria-hidden="true" />
      <span class="check__label">{{ view.label }}</span>
      <time v-if="view.duration !== null">{{ view.duration }}</time>
    </button>

    <template v-if="groups.passed.length > 0">
      <button
        type="button"
        class="check check--toggle"
        :aria-expanded="passedOpen"
        @click="passedOpen = !passedOpen"
      >
        <Check class="icon icon--sm c-approved" aria-hidden="true" />
        <span class="check__label">{{ groups.passed.length }} passed</span>
        <ChevronDown v-if="passedOpen" class="icon icon--xs check__chevron" aria-hidden="true" />
        <ChevronRight v-else class="icon icon--xs check__chevron" aria-hidden="true" />
      </button>
      <template v-if="passedOpen">
        <button
          v-for="(view, index) in groups.passed"
          :key="rowKey(view, index + 2000)"
          type="button"
          class="check"
          :disabled="view.check.url === null"
          @click="openCheck(view.check)"
        >
          <Check class="icon icon--sm c-approved" aria-hidden="true" />
          <span class="check__label">{{ view.label }}</span>
          <time v-if="view.duration !== null">{{ view.duration }}</time>
        </button>
      </template>
    </template>
  </section>
</template>

<style scoped>
.icon {
  width: 16px;
  height: 16px;
  flex: none;
  stroke: currentColor;
  fill: none;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.icon--sm {
  width: 14px;
  height: 14px;
}

.icon--xs {
  width: 12px;
  height: 12px;
  stroke-width: 2.5;
}

.block {
  margin-top: 22px;
  min-width: 0;
}

.block__head {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0 0 9px;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
}

.check {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  height: 28px;
  padding: 0;
  border: 0;
  background: none;
  font: inherit;
  font-size: var(--fs-12);
  color: var(--text);
  text-align: left;
  cursor: pointer;
  min-width: 0;
}

.check:disabled {
  cursor: default;
}

.check:hover:not(:disabled) .check__label {
  color: var(--text-strong);
}

.check__label {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.check time {
  margin-left: auto;
  font: var(--fs-10) var(--font-mono);
  color: var(--text-faint);
}

.check__chevron {
  margin-left: auto;
  color: var(--text-faint);
}

.c-approved {
  color: var(--success);
}

.c-changes {
  color: var(--danger);
}

.c-queued {
  color: var(--warning);
}
</style>
