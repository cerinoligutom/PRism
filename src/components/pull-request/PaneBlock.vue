<script setup lang="ts">
import { ref } from "vue";
import { ChevronDown, ChevronRight } from "@lucide/vue";

import { formatNumber } from "@/lib/format";

const props = withDefaults(
  defineProps<{
    label: string;
    count?: number | null;
    headingId?: string;
    foldable?: boolean;
    defaultOpen?: boolean;
  }>(),
  {
    count: null,
    headingId: undefined,
    foldable: false,
    defaultOpen: true,
  },
);

const open = ref(props.defaultOpen);
</script>

<template>
  <section class="block" :aria-labelledby="props.headingId">
    <h3 v-if="props.foldable" :id="props.headingId" class="block__heading">
      <button
        type="button"
        class="block__head block__head--toggle"
        :aria-expanded="open"
        @click="open = !open"
      >
        <ChevronDown v-if="open" class="icon icon--sm block__chevron" aria-hidden="true" />
        <ChevronRight v-else class="icon icon--sm block__chevron" aria-hidden="true" />
        {{ props.label }}
        <span v-if="props.count !== null" class="section__count">{{ formatNumber(props.count) }}</span>
        <slot name="mark" />
        <span v-if="$slots.right" class="block__right"><slot name="right" /></span>
      </button>
    </h3>
    <h3 v-else :id="props.headingId" class="block__head">
      {{ props.label }}
      <span v-if="props.count !== null" class="section__count">{{ formatNumber(props.count) }}</span>
      <slot name="mark" />
      <span v-if="$slots.right" class="block__right"><slot name="right" /></span>
    </h3>
    <template v-if="!props.foldable || open">
      <slot />
    </template>
  </section>
</template>

<style scoped>
.block {
  margin-top: 22px;
  min-width: 0;
}

.block__heading {
  margin: 0;
  font-family: var(--font-sans);
  font-size: var(--fs-12);
  font-weight: 600;
  line-height: var(--lh-tight);
  color: var(--text-strong);
}

.block__head {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  margin: 0 0 9px;
  padding: 0;
  border: 0;
  background: none;
  font-family: var(--font-sans);
  font-size: var(--fs-12);
  font-weight: 600;
  line-height: var(--lh-tight);
  color: var(--text-strong);
  text-align: left;
}

.block__head--toggle {
  cursor: pointer;
  gap: 4px;
  width: calc(100% + 18px);
  margin-left: -18px;
  outline-offset: 0;
}

.block__head--toggle .section__count {
  margin-left: 4px;
}

.block__chevron {
  color: var(--text-faint);
}

.block__head--toggle:hover .block__chevron,
.block__head--toggle:hover .section__count {
  color: var(--text);
}

.section__count {
  font-family: var(--font-sans);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  font-weight: 500;
  line-height: 1;
  color: var(--text-faint);
}

.block__right {
  display: inline-flex;
  font-variant-numeric: tabular-nums;
  align-items: center;
  gap: 4px;
  margin-left: auto;
  flex: none;
  font-size: var(--fs-11);
  font-weight: 400;
  color: var(--text-faint);
  white-space: nowrap;
}
</style>
