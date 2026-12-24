<script setup lang="ts">
import { computed, ref } from "vue";

import type { Row } from "@/api/types";
import ListBanners from "@/components/shell/ListBanners.vue";
import PageWithPane from "@/components/shell/PageWithPane.vue";
import SearchField from "@/components/shell/SearchField.vue";
import { useRowFocus } from "@/composables/useRowFocus";
import ViewOptionsPopover from "@/components/shell/ViewOptionsPopover.vue";

const props = withDefaults(
  defineProps<{
    title: string;
    summary?: string;
    search?: string;
    searchPlaceholder?: string;
    showSections?: boolean;
    rows?: readonly Row[];
    empty?: boolean;
  }>(),
  {
    summary: "",
    search: "",
    searchPlaceholder: "Search or filter",
    showSections: false,
    rows: undefined,
    empty: false,
  },
);

const emit = defineEmits<{
  "update:search": [value: string];
}>();

const listEl = ref<HTMLElement | null>(null);
useRowFocus(listEl);

const searchModel = computed<string>({
  get: () => props.search,
  set: (value) => emit("update:search", value),
});
</script>

<template>
  <PageWithPane :rows="props.rows">
    <main ref="listEl" class="list">
      <header class="list__head">
        <h1 class="list__title">{{ props.title }}</h1>
        <span v-if="props.summary.length > 0" class="list__summary">
          {{ props.summary }}
        </span>
        <div class="list__tools">
          <slot name="actions">
            <SearchField v-model="searchModel" :placeholder="props.searchPlaceholder" />
            <ViewOptionsPopover :show-sections="props.showSections" />
          </slot>
        </div>
      </header>

      <ListBanners />

      <div v-if="$slots.toolbar" class="list__toolbar">
        <slot name="toolbar" />
      </div>

      <div v-if="props.empty" class="list__empty">
        <slot name="empty" />
      </div>
      <div v-else class="list__scroll scroll">
        <slot />
      </div>
    </main>
  </PageWithPane>
</template>

<style scoped>
.list {
  --stat-columns: 92px 76px 62px 108px;
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  background: var(--bg-1);
  container: list / inline-size;
}

.list__head {
  display: flex;
  align-items: center;
  gap: 12px;
  height: 52px;
  padding: 0 16px 0 20px;
  border-bottom: 1px solid var(--border-1);
  flex: none;
  min-width: 0;
}

.list__title {
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
  white-space: nowrap;
  flex: none;
}

.list__summary {
  color: var(--text-faint);
  font-size: var(--fs-11);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  min-width: 0;
  flex: 0 1 auto;
}

.list__tools {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 6px;
  flex: none;
  min-width: 0;
}

.list__toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  padding: 8px 16px 8px 20px;
  border-bottom: 1px solid var(--border-1);
  flex: none;
}

.list__scroll {
  overflow: auto;
  flex: 1;
  min-height: 0;
  padding-bottom: 32px;
}

.list__empty {
  flex: 1;
  min-height: 0;
  display: flex;
}

@container list (width < 780px) {
  .list__summary {
    display: none;
  }

  .list__tools {
    flex: 1 1 auto;
  }
}

:root[data-density="compact"] .list {
  --stat-columns: 72px 76px 62px 168px;
}
</style>
