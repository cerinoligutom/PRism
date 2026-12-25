<script setup lang="ts">
import { computed, useId } from "vue";
import { ChevronDown, ChevronRight, Info } from "@lucide/vue";

import type { Section } from "@/api/types";
import PRismCheckSign from "@/components/ui/PRismCheckSign.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import SectionIcon from "@/components/ui/SectionIcon.vue";
import { formatNumber } from "@/lib/format";

const props = withDefaults(
  defineProps<{
    title: string;
    titleId?: string;
    controls?: string;
    folded?: boolean;
    count?: number;
    fresh?: number;
    needYou?: number;
    failing?: number;
    explanation?: string;
    section?: Section;
  }>(),
  {
    titleId: undefined,
    controls: undefined,
    folded: undefined,
    count: undefined,
    fresh: 0,
    needYou: 0,
    failing: 0,
    explanation: undefined,
    section: undefined,
  },
);

const emit = defineEmits<{
  toggle: [];
}>();

const generatedId = useId();
const headingId = computed(() => props.titleId ?? generatedId);
const isFolded = computed(() => props.folded === true);
const countText = computed(() =>
  props.count === undefined ? "" : formatNumber(props.count),
);
const newText = computed(() => `${formatNumber(props.fresh)} new`);
const needYouText = computed(
  () =>
    `${formatNumber(props.needYou)} ${props.needYou === 1 ? "needs you" : "need you"}`,
);
const failingText = computed(() => `${formatNumber(props.failing)} failing`);
</script>

<template>
  <header
    class="group-head"
    :class="{ 'group-head--fixed': props.folded === undefined }"
  >
    <h2 :id="headingId" class="group-head__title">
      <button
        v-if="props.folded !== undefined"
        type="button"
        class="group-head__toggle"
        :aria-expanded="!isFolded"
        :aria-controls="props.controls"
        @click="emit('toggle')"
      >
        <ChevronRight v-if="isFolded" class="icon icon--sm" aria-hidden="true" />
        <ChevronDown v-else class="icon icon--sm" aria-hidden="true" />
        <PRismTooltip
          v-if="props.section !== undefined"
          :text="props.explanation"
          side="left"
          :as-child="true"
        >
          <SectionIcon :section="props.section" />
        </PRismTooltip>
        <span class="group-head__name">{{ props.title }}</span>
      </button>
      <span v-else class="group-head__name">{{ props.title }}</span>
    </h2>
    <PRismTooltip
      v-if="props.explanation !== undefined"
      :text="props.explanation"
      :as-child="true"
    >
      <button
        type="button"
        class="group-head__info"
        :aria-label="`About ${props.title}`"
      >
        <Info class="icon icon--sm" aria-hidden="true" />
      </button>
    </PRismTooltip>
    <span v-if="props.count !== undefined" class="group-head__count">{{ countText }}</span>
    <span v-if="props.fresh > 0" class="group-head__sum group-head__new">
      <span class="group-head__dot" aria-hidden="true"></span>{{ newText }}
    </span>
    <span v-if="props.needYou > 0" class="group-head__sum group-head__you">
      <span class="group-head__block" aria-hidden="true"></span>{{ needYouText }}
    </span>
    <span v-if="props.failing > 0" class="group-head__sum group-head__failing">
      <PRismCheckSign state="failed" :size="12" />{{ failingText }}
    </span>
    <div v-if="$slots.default" class="group-head__end">
      <slot />
    </div>
  </header>
</template>

<style scoped>
.group-head {
  position: sticky;
  top: 0;
  z-index: 2;
  display: flex;
  align-items: center;
  gap: 7px;
  height: var(--head-height);
  padding: 0 calc(16px - var(--bar)) 0 9px;
  background: var(--bg-2);
  border-bottom: 1px solid var(--border-1);
}

.group-head--fixed {
  padding-left: 30px;
}

.group-head:has(.group-head__toggle:hover) {
  background: var(--bg-3);
}

.group-head__title {
  display: flex;
  align-items: center;
  gap: 7px;
  flex: 0 1 auto;
  min-width: 0;
  margin: 0;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
  white-space: nowrap;
}

.group-head__toggle {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
  padding: 0;
  border: 0;
  border-radius: var(--r-2);
  background: none;
  font: inherit;
  color: inherit;
  cursor: pointer;
}

/* Makes the whole head fold, below the info button and what's at the end. */
.group-head__toggle::after {
  content: "";
  position: absolute;
  inset: 0;
}

/* Above what covers the head, so that it can be pointed at. A click on it still folds. */
.group-head__toggle .section-icon {
  position: relative;
  z-index: 1;
}

.group-head__toggle .icon {
  flex: none;
  color: var(--text-faint);
}

.group-head__name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.group-head__info {
  position: relative;
  z-index: 1;
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  margin: -5px;
  padding: 0;
  border: 0;
  border-radius: var(--r-2);
  background: none;
  color: var(--text-faint);
  cursor: pointer;
}

.group-head__info:hover {
  color: var(--text);
}

.group-head__count {
  flex: none;
  font-family: var(--font-sans);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  font-weight: 500;
  line-height: 1;
  color: var(--text-faint);
}

.group-head__sum {
  display: inline-flex;
  flex: none;
  align-items: center;
  gap: 5px;
  margin-left: 5px;
  font-family: var(--font-sans);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  font-weight: 500;
  line-height: 1;
  color: var(--text-mute);
  white-space: nowrap;
}

.group-head__dot {
  flex: none;
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--accent);
}

.group-head__block {
  flex: none;
  width: 8px;
  height: 10px;
  border-radius: 2px;
  background: var(--accent);
}

.group-head__end {
  position: relative;
  z-index: 1;
  display: flex;
  flex: none;
  align-items: center;
  justify-content: flex-end;
  margin-left: auto;
}

/* Too little room for a name and all three. The rows below still show what fails. */
@container list (width < 460px) {
  .group-head__failing {
    display: none;
  }
}
</style>
