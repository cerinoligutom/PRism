<script setup lang="ts">
import { computed, useId } from "vue";
import { ChevronDown, ChevronRight, Info } from "@lucide/vue";

import type { Row } from "@/api/types";
import ListRows from "@/components/shell/ListRows.vue";
import OpenAll from "@/components/shell/OpenAll.vue";
import PRismMark from "@/components/ui/PRismMark.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatNumber } from "@/lib/format";

const props = withDefaults(
  defineProps<{
    rows: readonly Row[];
    now: number;
    compact: boolean;
    openKey: string | null;
    title?: string;
    count?: number;
    fresh?: number;
    explanation?: string;
    folded?: boolean;
    archived?: boolean;
    sums?: boolean;
  }>(),
  {
    title: "All pull requests",
    count: undefined,
    fresh: undefined,
    explanation: undefined,
    folded: undefined,
    archived: false,
    sums: true,
  },
);

const emit = defineEmits<{
  toggle: [];
}>();

const titleId = useId();
const bodyId = useId();
const isFolded = computed(() => props.folded === true);
const countText = computed(() => formatNumber(props.count ?? props.rows.length));
const freshCount = computed(
  () => props.fresh ?? props.rows.filter((row) => row.is_new).length,
);
const newText = computed(() => `${formatNumber(freshCount.value)} new`);
/** Nothing in the archive needs anyone. */
const showSums = computed(() => props.sums && !props.archived);
const needYouCount = computed(() =>
  showSums.value ? props.rows.filter((row) => row.asks.length > 0).length : 0,
);
const needYouText = computed(
  () =>
    `${formatNumber(needYouCount.value)} ${needYouCount.value === 1 ? "needs you" : "need you"}`,
);
const failingCount = computed(() =>
  showSums.value ? props.rows.filter((row) => row.checks.state === "failed").length : 0,
);
const failingText = computed(() => `${formatNumber(failingCount.value)} failing`);
</script>

<template>
  <section class="list-group" data-row-group :aria-labelledby="titleId">
    <header
      class="list-group__head"
      :class="{ 'list-group__head--fixed': props.folded === undefined }"
    >
      <h2 :id="titleId" class="list-group__title">
        <button
          v-if="props.folded !== undefined"
          type="button"
          class="list-group__toggle"
          :aria-expanded="!isFolded"
          :aria-controls="bodyId"
          @click="emit('toggle')"
        >
          <ChevronRight v-if="isFolded" class="icon icon--sm" aria-hidden="true" />
          <ChevronDown v-else class="icon icon--sm" aria-hidden="true" />
          <span class="list-group__name">{{ props.title }}</span>
        </button>
        <span v-else class="list-group__name">{{ props.title }}</span>
      </h2>
      <PRismTooltip
        v-if="props.explanation !== undefined"
        :text="props.explanation"
        :as-child="true"
      >
        <button
          type="button"
          class="list-group__info"
          :aria-label="`About ${props.title}`"
        >
          <Info class="icon icon--sm" aria-hidden="true" />
        </button>
      </PRismTooltip>
      <span class="list-group__count">{{ countText }}</span>
      <span v-if="freshCount > 0" class="list-group__sum list-group__new">
        <span class="list-group__dot" aria-hidden="true"></span>{{ newText }}
      </span>
      <span v-if="needYouCount > 0" class="list-group__sum list-group__you">
        <span class="list-group__block" aria-hidden="true"></span>{{ needYouText }}
      </span>
      <span v-if="failingCount > 0" class="list-group__sum list-group__failing">
        <PRismMark kind="stop" :size="12" />{{ failingText }}
      </span>
      <div class="list-group__open">
        <OpenAll :rows="props.rows" />
      </div>
    </header>

    <div v-if="!isFolded" :id="bodyId">
      <ListRows
        :rows="props.rows"
        :now="props.now"
        :compact="props.compact"
        :open-key="props.openKey"
        :archived="props.archived"
      />
      <slot />
    </div>
  </section>
</template>

<style scoped>
.list-group__head {
  position: sticky;
  top: 0;
  z-index: 2;
  display: flex;
  align-items: center;
  gap: 7px;
  height: 34px;
  padding: 0 16px 0 12px;
  background: color-mix(in oklab, var(--bg-2) 94%, transparent);
  backdrop-filter: blur(8px);
  border-bottom: 1px solid var(--border-1);
}

/* Without a chevron the title stands below the page's own. */
.list-group__head--fixed {
  padding-left: 20px;
}

.list-group + .list-group .list-group__head {
  border-top: 1px solid var(--border-1);
  margin-top: -1px;
}

.list-group__title {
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

.list-group__toggle {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
  padding: 0;
  border: 0;
  background: none;
  font: inherit;
  color: inherit;
  cursor: pointer;
}

.list-group__toggle .icon {
  flex: none;
  color: var(--text-faint);
}

.list-group__name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.list-group__info {
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  margin: -5px;
  padding: 0;
  border: 0;
  background: none;
  color: var(--text-faint);
  cursor: pointer;
}

.list-group__info:hover {
  color: var(--text);
}

.list-group__count {
  flex: none;
  font-family: var(--font-sans);
  font-size: var(--fs-10);
  font-variant-numeric: tabular-nums;
  font-weight: 500;
  line-height: 1;
  color: var(--text-faint);
}

.list-group__sum {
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

.list-group__dot {
  flex: none;
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--accent);
}

.list-group__block {
  flex: none;
  width: 8px;
  height: 10px;
  border-radius: 2px;
  background: var(--accent);
}

.list-group__open {
  display: flex;
  flex: none;
  align-items: center;
  justify-content: flex-end;
  margin-left: auto;
}

/* Too little room for a name and all three. The rows below still show what fails. */
@container list (width < 460px) {
  .list-group__failing {
    display: none;
  }
}

:root[data-density="compact"] .list-group__head {
  height: 30px;
}
</style>
