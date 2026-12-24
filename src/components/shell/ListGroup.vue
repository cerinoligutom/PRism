<script setup lang="ts">
import { computed, useId } from "vue";
import { ChevronDown, ChevronRight, Info } from "@lucide/vue";

import type { Row } from "@/api/types";
import ListRows from "@/components/shell/ListRows.vue";
import OpenAll from "@/components/shell/OpenAll.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { formatNumber } from "@/lib/format";

const props = withDefaults(
  defineProps<{
    rows: readonly Row[];
    now: number;
    compact: boolean;
    openKey: string | null;
    showColumns: boolean;
    title?: string;
    count?: number;
    fresh?: number;
    explanation?: string;
    folded?: boolean;
    archived?: boolean;
  }>(),
  {
    title: undefined,
    count: undefined,
    fresh: undefined,
    explanation: undefined,
    folded: undefined,
    archived: false,
  },
);

const emit = defineEmits<{
  toggle: [];
}>();

const titleId = useId();
const bodyId = useId();
const hasTitle = computed(() => props.title !== undefined);
const isFolded = computed(() => props.folded === true);
const countText = computed(() => formatNumber(props.count ?? props.rows.length));
</script>

<template>
  <section
    class="list-group"
    data-row-group
    :aria-labelledby="hasTitle ? titleId : undefined"
    :aria-label="hasTitle ? undefined : 'Pull requests'"
  >
    <header class="list-group__head">
      <h2 v-if="hasTitle" :id="titleId" class="list-group__title">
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
        <PRismTooltip
          v-if="props.explanation !== undefined && props.title !== undefined"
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
        <span v-if="(props.fresh ?? 0) > 0" class="list-group__new">
          {{ props.fresh }} new
        </span>
      </h2>
      <span v-else class="list-group__placeholder" aria-hidden="true">Pull request</span>
      <div class="list-group__open">
        <OpenAll :rows="props.rows" />
      </div>
      <span class="list-group__columns" aria-hidden="true">
        <template v-if="props.showColumns">
          <span>Threads</span>
          <span>Reviewers</span>
          <span>Checks</span>
          <span>Status</span>
        </template>
      </span>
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
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto auto;
  column-gap: 8px;
  align-items: center;
  height: 34px;
  padding: 0 16px 0 12px;
  background: color-mix(in oklab, var(--bg-2) 94%, transparent);
  backdrop-filter: blur(8px);
  border-bottom: 1px solid var(--border-1);
}

.list-group + .list-group .list-group__head {
  border-top: 1px solid var(--border-1);
  margin-top: -1px;
}

.list-group__title {
  display: flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
  margin: 0;
  font-size: var(--fs-12);
  font-weight: 600;
  color: var(--text-strong);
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
  color: var(--text-faint);
}

.list-group__name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.list-group__placeholder {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: var(--fs-10);
  color: var(--text-faint);
}

.list-group__count {
  flex: none;
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  font-weight: 500;
  line-height: 1;
  color: var(--text-faint);
}

.list-group__new {
  flex: none;
  font-family: var(--font-sans);
  font-size: var(--fs-10);
  font-weight: 500;
  line-height: 1;
  color: var(--accent-strong);
}

.list-group__info {
  display: inline-flex;
  flex: none;
  align-items: center;
  padding: 0;
  border: 0;
  background: none;
  color: var(--text-faint);
  cursor: pointer;
}

.list-group__info:hover {
  color: var(--text);
}

.list-group__open {
  display: flex;
  align-items: center;
  justify-content: flex-end;
}

/* Takes its width without the names too, so "Open all" is at the same place in every group. */
.list-group__columns {
  display: grid;
  grid-template-columns: var(--stat-columns);
  column-gap: 14px;
  font-size: var(--fs-10);
  color: var(--text-faint);
}

@container list (width < 780px) {
  .list-group__head {
    grid-template-columns: minmax(0, 1fr) auto;
  }

  .list-group__columns {
    display: none;
  }
}

:root[data-density="compact"] .list-group__head {
  height: 30px;
}
</style>
